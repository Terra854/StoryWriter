//! Build a single permitted view before rendering prompts. Preview state lives in memory only.
use super::{
    execution::{Clock, MonotonicClock},
    request_identity::fingerprint,
};
use crate::models::{
    ai_harness_assistant_chat::{
        AssistantAvailableDocument, AssistantChatRequest, AssistantLoadedDocument,
    },
    ai_harness_selection_edit::SelectionEditRequest,
    continuity_audit::ContinuityAuditRequest,
    model_profile::ModelProfile,
    world_entry::WorldEntry,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::{LazyLock, Mutex},
};
use uuid::Uuid;

/// One opaque approval is bound to a single window and request.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Execution {
    pub version: u32,
    pub operation_id: String,
    pub preview_id: String,
    pub scope_revision: u64,
    pub profile_id: String,
    pub route: String,
}

/// Scope resets to the active target when a new session begins.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Scope {
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub document_ids: Vec<String>,
    #[serde(default)]
    pub revision: u64,
}

/// Original command input is normalized to its Rust representation before comparison.
#[derive(Deserialize)]
pub struct PrepareRequest {
    pub operation_id: String,
    pub session_id: String,
    pub workflow: String,
    pub profile_id: Option<String>,
    #[serde(default)]
    pub scope: Scope,
    pub input: Value,
}

/// The registry stores only binding metadata, never a second copy of author text.
#[derive(Debug)]
pub struct Ticket {
    pub execution: Execution,
    pub session_id: String,
    pub scope: Scope,
    owner: String,
    workflow: String,
    digest: String,
    issued: u64,
}
impl Ticket {
    /// Recomputing the binding also detects profile edits and changed disk sources.
    pub fn validate(&self, digest: &str) -> Result<(), String> {
        if self.digest != digest {
            return Err("stale_source".into());
        }
        Ok(())
    }
}

/// A monotonic TTL cannot be extended by changing the system's date.
pub const PREVIEW_MS: u64 = 300_000;

/// Guard owner checks and single use in one critical section without filesystem I/O.
pub struct PreviewBook<C> {
    clock: C,
    tickets: Mutex<HashMap<String, Ticket>>,
}
impl<C: Clock> PreviewBook<C> {
    /// The production registry and controlled test clock share the same checks.
    pub fn new(clock: C) -> Self {
        Self { clock, tickets: Mutex::new(HashMap::new()) }
    }
    /// A refreshed preview invalidates any pending reference for this operation.
    pub fn issue(
        &self,
        owner: &str,
        session: &str,
        operation: &str,
        workflow: &str,
        profile: &str,
        digest: &str,
        scope: Scope,
        route: &str,
    ) -> Result<Execution, String> {
        let execution = Execution {
            version: 1,
            operation_id: operation.into(),
            profile_id: profile.into(),
            preview_id: Uuid::new_v4().to_string(),
            scope_revision: scope.revision,
            route: route.into(),
        };
        let mut book = self.tickets.lock().map_err(|_| "preview_invalid")?;
        let issued = self.clock.now_ms();
        book.retain(|_, t| {
            issued.saturating_sub(t.issued) < PREVIEW_MS
                && !(t.owner == owner && t.execution.operation_id == operation)
        });
        book.insert(
            execution.preview_id.clone(),
            Ticket {
                execution: execution.clone(),
                session_id: session.into(),
                owner: owner.into(),
                workflow: workflow.into(),
                digest: digest.into(),
                scope,
                issued,
            },
        );
        Ok(execution)
    }
    /// A foreign window cannot consume or invalidate the owner's token.
    pub fn consume(
        &self,
        owner: &str,
        workflow: &str,
        execution: &Execution,
    ) -> Result<Ticket, String> {
        let mut book = self.tickets.lock().map_err(|_| "preview_invalid")?;
        let t = book.get(&execution.preview_id).ok_or("preview_invalid")?;
        // The only alternate offered by an automatic preview is to forbid splitting.
        let mut permitted = t.execution.clone();
        if permitted.route == "automatic" && execution.route == "direct" {
            permitted.route = "direct".into();
        }
        if t.owner != owner || t.workflow != workflow || &permitted != execution {
            return Err("preview_invalid".into());
        }
        let ticket = book.remove(&execution.preview_id).ok_or("preview_invalid")?;
        if self.clock.now_ms().saturating_sub(ticket.issued) >= PREVIEW_MS {
            return Err("preview_expired".into());
        }
        Ok(ticket)
    }
    /// Closing a window or cancelling a pending operation revokes local consent.
    pub fn revoke(&self, owner: &str, operation: Option<&str>) {
        if let Ok(mut book) = self.tickets.lock() {
            book.retain(|_, t| {
                t.owner != owner || operation.is_some_and(|op| op != t.execution.operation_id)
            });
        }
    }
}

/// Use both parts of the source identity, including for world entries.
pub type Sources = HashSet<(String, String)>;

/// Remove material outside the scope before assembling candidates or history.
pub fn project_input(input: &mut Value, allowed: &Sources, project: bool) -> Result<(), String> {
    for key in ["loaded_context_documents", "context_documents"] {
        let mut seen = HashSet::new();
        if let Some(items) = input[key].as_array_mut() {
            items.retain(|item| {
                let id = (
                    item["story_id"].as_str().unwrap_or_default().to_owned(),
                    item["document_id"].as_str().unwrap_or_default().to_owned(),
                );
                allowed.contains(&id) && seen.insert(id)
            })
        }
    }
    if !project && input.get("conversation_turns").is_some() {
        input["conversation_turns"] = json!([])
    }
    Ok(())
}

/// The private snapshot travels with the future across Tokio worker threads.
pub struct Approved {
    pub profile: ModelProfile,
    pub allowed: Sources,
    catalog: Vec<AssistantAvailableDocument>,
    world: Vec<WorldEntry>,
    pub operation_id: String,
    pub session_id: String,
    pub target_id: String,
    pub route: String,
    pub expires_ms: u64,
    pub section_targets: usize,
}
tokio::task_local! {static CURRENT: Approved;}
/// Pending submissions are isolated from the context of already-running operations.
pub static PREVIEWS: LazyLock<PreviewBook<MonotonicClock>> =
    LazyLock::new(|| PreviewBook::new(MonotonicClock::default()));

/// Run follow-ups inside the original profile and permissions, irrespective of tab changes.
pub async fn within<T>(approved: Approved, work: impl std::future::Future<Output = T>) -> T {
    CURRENT.scope(approved, work).await
}

/// Noninteractive diagnostic fixtures use their own explicit scenario permissions.
pub fn permits(story: &str, document: &str) -> bool {
    CURRENT
        .try_with(|a| a.allowed.contains(&(story.to_owned(), document.to_owned())))
        .unwrap_or(true)
}

/// Do not let later title changes enter an approved operation's catalog.
pub fn pinned_catalog() -> Option<Vec<AssistantAvailableDocument>> {
    CURRENT.try_with(|a| a.catalog.clone()).ok()
}

/// Follow-ups see the original, permitted metadata including open blank notes.
pub fn pinned_world() -> Option<Vec<WorldEntry>> {
    CURRENT.try_with(|a| a.world.clone()).ok()
}

/// Legacy service tests and explicitly authorized harness operations resolve their own profiles.
pub fn pinned_profile() -> Option<ModelProfile> {
    CURRENT.try_with(|a| a.profile.clone()).ok()
}

/// Check preview TTL again immediately before the first content disclosure.
pub fn now_ms() -> u64 {
    PREVIEWS.clock.now_ms()
}

/// Convert omitted optional fields into exactly the same shape Tauri will dispatch.
fn normalize(workflow: &str, input: Value) -> Result<Value, String> {
    fn typed<T: serde::de::DeserializeOwned + Serialize>(input: Value) -> Result<Value, String> {
        let request: T = serde_json::from_value(input).map_err(|_| "invalid_ai_request")?;
        serde_json::to_value(request).map_err(|_| "invalid_ai_request".into())
    }
    if input.get("model_response").is_some_and(|v| !v.is_null())
        || input["model_responses"].as_array().is_some_and(|v| !v.is_empty())
    {
        return Err("mock_input_forbidden".into());
    }
    match workflow {
        "chat" => typed::<AssistantChatRequest>(input),
        "continuity" => typed::<ContinuityAuditRequest>(input),
        "rewrite" | "expand" | "condense" if input["workflow"] == workflow => {
            typed::<SelectionEditRequest>(input)
        }
        _ => Err("unsupported_workflow".into()),
    }
}

/// Only permitted, frozen document snapshots are used for follow-up retrieval.
struct Projection {
    digest: String,
    profile: ModelProfile,
    input: Value,
    allowed: Sources,
    target: String,
    summary: Value,
    route: String,
    catalog: Vec<AssistantAvailableDocument>,
    world: Vec<WorldEntry>,
}

/// Resolve a public choice privately. Never include the vault value in the response.
fn project(request: PrepareRequest) -> Result<Projection, String> {
    use super::model_connection_profiles::{active_model_profile, model_profile_by_id};
    let original = normalize(&request.workflow, request.input)?;
    let profile = match request.profile_id.as_deref().or(original["model_profile_id"].as_str()) {
        Some(id) if !id.is_empty() => model_profile_by_id(id)?,
        _ => active_model_profile()?.ok_or("profile_unavailable")?,
    };
    if original["model_profile_id"].as_str().is_some_and(|id| !id.is_empty() && id != profile.id) {
        return Err("profile_changed".into());
    }
    // Never display embedded credentials or pass them to a different service via redirects.
    let endpoint =
        reqwest::Url::parse(&profile.model_service_address).map_err(|_| "invalid_destination")?;
    if !matches!(endpoint.scheme(), "http" | "https")
        || !endpoint.username().is_empty()
        || endpoint.password().is_some()
        || endpoint.query().is_some()
        || endpoint.fragment().is_some()
    {
        return Err("invalid_destination".into());
    }
    let mut input = original.clone();
    let root = Path::new(original["project_path"].as_str().ok_or("invalid_project")?);
    let workspace = crate::services::project_store::project_lifecycle::read_workspace(root)?;
    let target = original["document_id"]
        .as_str()
        .or(original["loaded_document"]["document_id"].as_str())
        .ok_or("target_required")?
        .to_owned();
    let story = original["story_id"]
        .as_str()
        .or(original["loaded_document"]["story_id"].as_str())
        .ok_or("target_required")?;
    let project = request.scope.mode == "project";
    if !matches!(request.scope.mode.as_str(), "" | "active" | "selected" | "project") {
        return Err("invalid_scope".into());
    }
    let catalog = super::assistant_chat::build_document_catalog(&workspace);
    let mut included = vec![];
    let mut omitted = vec![];
    let mut blockers = vec![];
    let mut allowed = Sources::new();
    let mut snapshots = vec![];
    let mut active = None;
    let mut total = 0usize;
    if request.scope.mode == "selected" {
        let mut selected = HashSet::new();
        for id in &request.scope.document_ids {
            if !selected.insert(id) || catalog.iter().filter(|d| &d.document_id == id).count() != 1
            {
                return Err("invalid_scope".into());
            }
        }
    }
    for doc in &catalog {
        let is_target = doc.story_id == story && doc.document_id == target;
        let selected = request.scope.mode == "selected"
            && request.scope.document_ids.contains(&doc.document_id);
        if !is_target && !project && !selected {
            if doc.pinned {
                blockers.push(format!("Pinned source outside scope: {}", doc.title));
            }
            omitted.push(json!({"story_id":doc.story_id,"document_id":doc.document_id,"title":doc.title,"reason":if doc.pinned{"excluded pin"}else{"outside scope"}}));
            continue;
        }
        allowed.insert((doc.story_id.clone(), doc.document_id.clone()));
        let existing = std::iter::once(&original["loaded_document"])
            .chain(original["loaded_context_documents"].as_array().into_iter().flatten())
            .find(|v| v["story_id"] == doc.story_id && v["document_id"] == doc.document_id);
        let snapshot = if let Some(open) = existing {
            open.clone()
        } else {
            let saved = if doc.story_id == "world-entry" {
                super::context_assembly::read_target_world_entry(root, &doc.document_id)?
            } else {
                crate::services::project_store::project_lifecycle::read_document(
                    root,
                    &doc.story_id,
                    &doc.document_id,
                )?
            };
            json!(AssistantLoadedDocument {
                story_id: saved.story_id,
                document_id: saved.document_id,
                title: saved.title,
                content: saved.content,
                word_count: saved.word_count,
                scene_count: saved.scene_count
            })
        };
        let blank = snapshot["content"].as_str().is_some_and(str::is_empty);
        let reason = if blank && existing.is_some() {
            "open blank draft"
        } else if is_target {
            "active target"
        } else if doc.pinned {
            "required pin"
        } else {
            "available for retrieval"
        };
        included.push(json!({"story_id":doc.story_id,"document_id":doc.document_id,"title":snapshot["title"],"reason":reason}));
        if is_target && original["selection"]["text"].is_string() {
            // The surrounding excerpt is optional. The selected range itself must always fit.
            total =
                total.saturating_add(original["selection"]["text"].as_str().map_or(0, str::len));
        } else if is_target || doc.pinned {
            total = total.saturating_add(snapshot["content"].as_str().map_or(0, str::len));
        }
        if is_target {
            active = Some(snapshot)
        } else {
            snapshots.push(snapshot)
        }
    }
    let active = active.ok_or("stale_source")?;
    if !original["loaded_document"].is_null() && original["loaded_document"] != active {
        return Err("stale_source".into());
    }
    project_input(&mut input, &allowed, project)?;
    input["loaded_document"] = active;
    input["loaded_context_documents"] = Value::Array(snapshots);
    if request.workflow == "chat" {
        input["model_profile_id"] = json!(profile.id);
    }
    let mut catalog: Vec<_> = catalog
        .into_iter()
        .filter(|item| allowed.contains(&(item.story_id.clone(), item.document_id.clone())))
        .collect();
    // Use the visible title of an open draft instead of the last saved title.
    for item in &mut catalog {
        if let Some(snapshot) = std::iter::once(&input["loaded_document"])
            .chain(input["loaded_context_documents"].as_array().into_iter().flatten())
            .find(|v| v["story_id"] == item.story_id && v["document_id"] == item.document_id)
        {
            item.title = snapshot["title"].as_str().unwrap_or_default().to_owned();
        }
    }
    let mut world: Vec<_> = workspace
        .world_entries
        .into_iter()
        .filter(|item| allowed.contains(&("world-entry".into(), item.id.clone())))
        .collect();
    for item in &mut world {
        if let Some(open) = original["loaded_context_documents"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(std::iter::once(&original["loaded_document"]))
            .find(|v| v["story_id"] == "world-entry" && v["document_id"] == item.id)
        {
            // Never resurrect a saved summary when the open note is deliberately blank.
            item.summary = open["content"].as_str().unwrap_or_default().chars().take(320).collect();
            item.name = open["title"].as_str().unwrap_or_default().to_owned();
        }
    }
    let digest = fingerprint(&(
        &request.workflow,
        &request.session_id,
        &original,
        &request.scope,
        &profile,
        &input,
        &included,
        &blockers,
        &catalog,
        &world,
    ))?;
    total = total
        .saturating_add(input["question"].as_str().map_or(0, str::len))
        .saturating_add(input["instruction"].as_str().map_or(0, str::len));
    use crate::models::context::OutputClass;
    let question = input["question"].as_str().unwrap_or_default();
    let mode = input["sampling_mode"].as_str().unwrap_or_default().trim().to_lowercase();
    let broad = request.workflow == "chat"
        && !matches!(mode.as_str(), "editing" | "edit" | "ask" | "ask_mode")
        && (super::assistant_chat::question_requests_broad_story_edit(question)
            || super::assistant_chat::question_requests_document_wide_edit(question));
    let class = match request.workflow.as_str() {
        "chat" if broad => OutputClass::Prose,
        "chat" => OutputClass::Chat,
        "continuity" => OutputClass::Analysis,
        _ => OutputClass::Selection,
    };
    let required = super::budget::plan_budget(profile.context_limit, total, class, None);
    // This is an offline projection. Each rendered prompt is independently checked at admission.
    for turn in input["conversation_turns"].as_array().into_iter().flatten() {
        total = total
            .saturating_add(8)
            .saturating_add(turn["role"].as_str().map_or(0, str::len))
            .saturating_add(turn["text"].as_str().map_or(0, str::len));
    }
    let plan = super::budget::plan_budget(profile.context_limit, total, class, None);
    let split = (broad || request.workflow == "continuity")
        && super::large_task_routing::profile_uses_large_task_decomposition(&profile);
    let route = if split { "automatic" } else { "direct" }.to_owned();
    if let Err(reason) = super::large_task_routing::route_by_budget(&required, split) {
        blockers.push(reason);
    }
    let routes = match (split, required.shortfall) {
        (true, 0) => vec!["automatic", "direct"],
        (true, _) => vec!["automatic"],
        _ => vec!["direct"],
    };
    let summary = json!({
        "destination":profile.model_service_address,"model":profile.model_name,"context_limit":profile.context_limit,
        "settings":{"request_mode":profile.request_mode,"sampling_mode":input["sampling_mode"],
            "editing":profile.temperature_defaults.editing,"analysis":profile.temperature_defaults.analysis,
            "drafting":profile.temperature_defaults.drafting,"structured":profile.supports_json_response_format,
            "decomposition":profile.decomposition_enabled},
        "included":included,"omitted":omitted,"blockers":blockers,"routes":routes,
        "budget":{"estimated":true,"input_tokens":total,"output_tokens":plan.minimum,
            "margin":plan.margin,"shortfall":plan.shortfall},
        "expires_in_ms":PREVIEW_MS
    });
    Ok(Projection { digest, profile, input, allowed, target, summary, route, catalog, world })
}

/// Prepare locally. Store only the fingerprint and opaque approval binding.
pub fn prepare(owner: &str, request: PrepareRequest) -> Result<Value, String> {
    let operation = request.operation_id.clone();
    if Uuid::parse_str(&operation).is_err() || request.session_id.trim().is_empty() {
        return Err("invalid_operation".into());
    }
    let session = request.session_id.clone();
    let workflow = request.workflow.clone();
    let scope = request.scope.clone();
    let mut view = project(request)?;
    let token = PREVIEWS.issue(
        owner,
        &session,
        &operation,
        &workflow,
        &view.profile.id,
        &view.digest,
        scope,
        &view.route,
    )?;
    view.summary["execution"] = json!(token);
    Ok(view.summary)
}

/// Revalidate files and profile outside the registry lock. Only dispatch the permitted projection.
pub fn authorize<T: Serialize + serde::de::DeserializeOwned>(
    owner: &str,
    workflow: &str,
    input: T,
    execution: Option<Execution>,
) -> Result<(Approved, T), String> {
    let token = execution.ok_or("preview_required")?;
    let ticket = PREVIEWS.consume(owner, workflow, &token)?;
    let mut view = project(PrepareRequest {
        operation_id: token.operation_id.clone(),
        session_id: ticket.session_id.clone(),
        workflow: workflow.into(),
        scope: ticket.scope.clone(),
        profile_id: Some(token.profile_id),
        input: serde_json::to_value(input).map_err(|_| "invalid_ai_request")?,
    })?;
    ticket.validate(&view.digest)?;
    if !view.summary["routes"]
        .as_array()
        .is_some_and(|routes| routes.iter().any(|r| r == &token.route))
    {
        return Err("preview_invalid".into());
    }
    if view.summary["blockers"].as_array().is_some_and(|items| !items.is_empty()) {
        return Err("scope_changed".into());
    }
    let expires_ms = ticket.issued.saturating_add(PREVIEW_MS);
    if now_ms() >= expires_ms {
        return Err("preview_expired".into());
    }
    // Narrow the pinned settings only after validating the original saved profile.
    let section_targets = if token.route == "direct" {
        view.profile.decomposition_enabled = false;
        view.profile.broad_rewrite_strategy = "full_document_markdown".into();
        0
    } else if workflow == "continuity" {
        let audit = serde_json::from_value(view.input.clone()).map_err(|_| "invalid_ai_request")?;
        crate::services::continuity::continuity_audit::planned_audit_targets(
            &audit,
            &view.profile,
            &view.world,
        )?
    } else {
        let body = view.input["loaded_document"]["content"].as_str().unwrap_or_default();
        let pins = view.input["loaded_context_documents"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|doc| {
                view.catalog.iter().any(|d| {
                    d.pinned && d.story_id == doc["story_id"] && d.document_id == doc["document_id"]
                })
            })
            .fold(0usize, |n, doc| n.saturating_add(doc["content"].as_str().map_or(0, str::len)));
        let allowance = super::assistant_rewrite_decomposition::rewrite_section_allowance(
            view.profile.context_limit,
            view.input["question"].as_str().map_or(0, str::len),
            pins,
        );
        super::document_sections::bounded_sections(body, allowance)?.len()
    };
    let approved = Approved {
        section_targets,
        operation_id: token.operation_id,
        session_id: ticket.session_id,
        profile: view.profile,
        catalog: view.catalog,
        world: view.world,
        allowed: view.allowed,
        target_id: view.target,
        route: token.route,
        expires_ms,
    };
    Ok((approved, serde_json::from_value(view.input).map_err(|_| "invalid_ai_request")?))
}
