//! Build a single permitted view before rendering prompts. Preview state lives in memory only.
pub use super::scene_scope::SelectionMode;
mod chat_budget;
use super::{
    execution::{Clock, MonotonicClock},
    request_identity::fingerprint,
};
use crate::models::{
    ai_harness_assistant_chat::{AssistantAvailableDocument, AssistantChatRequest},
    ai_harness_selection_edit::{ContinueRequest, SelectionEditRequest},
    context_pin_context_entries::ContextEntryCandidate,
    continuity_audit::ContinuityAuditRequest,
    model_profile::ModelProfile,
    story_memory::{source_version, EvidenceAnchor, ScenePolicy, SourceDependency, SourceKey},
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
    /// A request opts in to an exact version and list of local writing guides.
    #[serde(default)]
    pub writing_guides: Option<super::writing_guides::GuideSelection>,
    /// Opt in per preview. This cannot broaden permissions or replace a required pin.
    #[serde(default)]
    pub semantic: bool,
    /// Additional chapters must have verified dates. Free-form notes are withheld.
    #[serde(default)]
    pub strict_scene: bool,
    /// Narrow supporting evidence to facts explicitly learned by this viewpoint.
    /// Kept on this approval only, separate from search, planning and global scene defaults.
    #[serde(default)]
    pub confirmed_only: bool,
    /// A source eligible for excerpts is never automatically eligible for a full-body request.
    #[serde(default)]
    pub allow_followups: bool,
    /// A mixed or undated active document requires its own full-document decision.
    #[serde(default)]
    pub allow_full_target: bool,
    /// An omitted choice must not expand a strict selection to undated prose.
    #[serde(default)]
    pub selection_context: Option<SelectionMode>,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub document_ids: Vec<String>,
    /// Full owners replace ambiguous chapter slugs. Legacy IDs need a unique catalog match.
    #[serde(default)]
    pub source_keys: Vec<SourceKey>,
    #[serde(default)]
    pub excluded_sources: Vec<SourceKey>,
    #[serde(default)]
    pub pinned_sources: Vec<SourceKey>,
    #[serde(default)]
    pub temporal: Option<ScenePolicy>,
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
    /// Revalidation must never extend the permission granted at preview time.
    pub(crate) fn expires_ms(&self) -> u64 {
        self.issued.saturating_add(PREVIEW_MS)
    }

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
    /// Only the explicitly selected, resolved guide text travels with this operation.
    writing_guidance: Option<String>,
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
    scene: ScenePolicy,
    confirmed_only: bool,
    project_id: String,
    evidence: super::memory_scope::Evidence,
}
tokio::task_local! {static CURRENT: Approved;}
// Audit section planning precedes the operation's task-local scope. Render its time
// policy identically during that synchronous cost check without exposing any sources.
tokio::task_local! {static PLANNING_SCENE: ScenePolicy;}
// Only formatting context is available before authorization. A renderer must not
// gain permission to read other documents just because an estimate was requested.
tokio::task_local! {static PLANNING_CHAT: chat_budget::RenderContext;}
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

/// Qualified follow-up references may only address this exact project and source kind.
/// Legacy provider paths are resolved separately against the filtered catalog.
pub(super) fn qualified_reference(key: &SourceKey) -> Option<(String, String)> {
    let story = match (key.kind.as_str(), key.story_id.as_deref()) {
        ("manuscript", Some(story)) if story != "world-entry" => story,
        ("world_entry", None) => "world-entry",
        _ => return None,
    };
    let pair = (story.to_string(), key.document_id.clone());
    CURRENT
        .try_with(|a| (a.project_id == key.project_id && a.allowed.contains(&pair)).then_some(pair))
        .ok()
        .flatten()
}

/// A present, empty snapshot means there are no eligible excerpts. Never fall back
/// to a broader local search merely because scoped retrieval found no match.
pub fn approved_candidates() -> Option<Vec<ContextEntryCandidate>> {
    CURRENT.try_with(|a| a.evidence.candidates.clone()).ok()
}

/// Supply the exact previewed guide without reopening notes or mixing it into retrieval.
pub(super) fn writing_guidance() -> Option<String> {
    CURRENT
        .try_with(|a| a.writing_guidance.clone())
        .or_else(|_| PLANNING_CHAT.try_with(|plan| plan.guidance.clone()))
        .ok()
        .flatten()
}

/// Persisted reviews include the approved time interpretation. Independent
/// diagnostic requests do not claim any character's knowledge.
pub fn approved_scene() -> ScenePolicy {
    CURRENT
        .try_with(|a| a.scene.clone())
        .or_else(|_| PLANNING_SCENE.try_with(Clone::clone))
        .unwrap_or_default()
}

/// Keep the model instruction tied to the same single-use approval as the filtered facts.
pub(super) fn confirmed_only() -> bool {
    CURRENT
        .try_with(|approval| approval.confirmed_only)
        .or_else(|_| PLANNING_CHAT.try_with(|plan| plan.confirmed_only))
        .unwrap_or(false)
}

/// While a selection is open, budget and render precisely the excerpt that was approved.
pub(super) fn selection_context() -> Option<(usize, String)> {
    CURRENT
        .try_with(|a| a.evidence.selection.as_ref().map(|s| (s.bytes(), s.excerpt.clone())))
        .or_else(|_| PLANNING_CHAT.try_with(|plan| plan.selection.clone()))
        .ok()
        .flatten()
}

/// Only bytes actually rendered after the cursor may influence a provider retry.
/// Do not infer this boundary by splitting author text on a literal marker.
pub(super) fn following_bytes() -> usize {
    CURRENT
        .try_with(|approved| {
            approved.evidence.selection.as_ref().map_or(0, |selection| selection.after_bytes)
        })
        .unwrap_or_default()
}

/// Recover an exact source only for an unchanged, locally resolved candidate.
pub fn candidate_anchor(candidate: &ContextEntryCandidate) -> Option<EvidenceAnchor> {
    CURRENT.try_with(|a| a.evidence.anchor(candidate)).ok().flatten()
}

/// Return metadata dependencies that can affect the interpretation of quoted text.
pub fn approved_dependencies() -> Vec<SourceDependency> {
    CURRENT.try_with(|a| a.evidence.dependencies.clone()).unwrap_or_default()
}

/// Publish provenance for evidence remaining after the final rendered budget check.
/// Discard any provider-authored links before a UI can present them as verified.
pub(super) fn attach_evidence(metadata: &mut Value, candidates: &[ContextEntryCandidate]) {
    if CURRENT.try_with(|_| ()).is_err() {
        return;
    }
    if !metadata.is_object() {
        *metadata = json!({});
    }
    let mut dependencies = std::collections::BTreeSet::new();
    let approved = approved_dependencies();
    // The active structure matters even for edits that cite no secondary passage.
    dependencies.extend(
        approved.iter().filter(|d| d.field == "scene_structure" && d.authority.is_none()).cloned(),
    );
    let mut excerpts = Vec::new();
    for candidate in candidates {
        let Some(anchor) = candidate_anchor(candidate) else { continue };
        dependencies.insert(SourceDependency {
            authority: None,
            source: anchor.source.clone(),
            field: anchor.field.clone(),
            version: anchor.version.clone(),
        });
        // Include an authority's date and status even when the quote itself has not
        // changed. Other approved fields were not used and must not affect this edit.
        let field = format!("metadata:{}", anchor.field);
        for dependency in &approved {
            let same = dependency.source == anchor.source;
            let parent = anchor.source.kind == "world_fact"
                && dependency.source.kind == "world_entry"
                && anchor.source.document_id == dependency.source.document_id
                && anchor.source.project_id == dependency.source.project_id;
            if (same
                && (matches!(dependency.field.as_str(), "metadata" | "scene_structure")
                    || dependency.field == field))
                || (parent && dependency.field == "metadata")
            {
                dependencies.insert(dependency.clone());
            }
        }
        excerpts.push(json!({"anchor":anchor,"reason":candidate.reason}));
    }
    metadata["evidence"] = Value::Array(excerpts);
    metadata["evidence_dependencies"] = json!(dependencies);
    metadata["confirmed_only"] = json!(confirmed_only());
}

/// Follow-ups may only continue when the rendered messages include every newly
/// requested body. A full source that lost its budget race cannot justify another call.
pub(super) fn verify_followups(
    requests: &[crate::models::ai_harness_assistant_chat::AssistantContextDocumentRequest],
    sent: &[ContextEntryCandidate],
) -> Result<(), String> {
    if CURRENT.try_with(|_| ()).is_err() {
        return Ok(());
    }
    for doc in requests.iter().filter(|d| d.source.as_deref() == Some("requested")) {
        let found = sent.iter().filter_map(candidate_anchor).any(|a| {
            a.source.story_id.as_deref().unwrap_or("world-entry") == doc.story_id
                && a.source.document_id == doc.document_id
                && a.field == "body"
                && source_version(&a.quote) == a.version
        });
        if !found {
            return Err("context_unavailable: requested evidence is missing or exceeds the available window".into());
        }
    }
    Ok(())
}

/// An already supplied full pin or a larger-than-window source cannot generate
/// a useful follow-up. Unknown paths are denied even if a caller forged its catalog.
pub(super) fn followup_blocker(story: &str, document: &str) -> Option<&'static str> {
    CURRENT
        .try_with(|a| {
            if !a.catalog.iter().any(|d| d.story_id == story && d.document_id == document) {
                return Some("not_found");
            }
            let key = (story.to_owned(), document.to_owned());
            let Some(size) = a.evidence.body_sizes.get(&key) else { return Some("not_found") };
            if *size == 0 {
                return Some("empty_source");
            }
            if a.catalog
                .iter()
                .any(|d| d.pinned && d.story_id == story && d.document_id == document)
            {
                return Some("already_in_context");
            }
            if a.evidence.anchors.iter().any(|anchor| {
                anchor.field == "body"
                    && anchor.source.story_id.as_deref().unwrap_or("world-entry") == story
                    && anchor.source.document_id == document
                    && anchor.quote.len() == *size
            }) {
                return Some("already_in_context");
            }
            if *size >= a.profile.context_limit {
                return Some("over_budget");
            }
            None
        })
        .ok()
        .flatten()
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
        "continue" if input["workflow"] == workflow => {
            let request: ContinueRequest =
                serde_json::from_value(input).map_err(|_| "invalid_ai_request")?;
            if !(1..=500).contains(&request.max_words) {
                return Err("invalid_word_limit".into());
            }
            if request.edit.loaded_document.story_id == "world-entry" {
                return Err("invalid_cursor".into());
            }
            serde_json::to_value(request).map_err(|_| "invalid_ai_request".into())
        }
        "rewrite" | "expand" | "condense" if input["workflow"] == workflow => {
            typed::<SelectionEditRequest>(input)
        }
        _ => Err("unsupported_workflow".into()),
    }
}

/// Only permitted, frozen document snapshots are used for follow-up retrieval.
struct Projection {
    chat_sections: usize,
    writing_guidance: Option<String>,
    digest: String,
    project_id: String,
    profile: ModelProfile,
    input: Value,
    allowed: Sources,
    target: String,
    summary: Value,
    route: String,
    evidence: super::memory_scope::Evidence,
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
    // Reusing one excerpt is never permission to send the rest of the thread.
    let reuse = &original["creative"]["reuse"];
    let mut reuse_bytes = 0;
    if !reuse.is_null() {
        let text = reuse["text"].as_str().ok_or("invalid_reuse")?;
        let label = reuse["label"].as_str().ok_or("invalid_reuse")?;
        if text.trim().is_empty()
            || text.len() > 12_000
            || label.trim().is_empty()
            || label.len() > 100
            || label.chars().any(char::is_control)
        {
            return Err("invalid_reuse".into());
        }
        reuse_bytes = text.len() + label.len();
        input["conversation_turns"] = json!([]);
    }
    let root = Path::new(original["project_path"].as_str().ok_or("invalid_project")?);
    let workspace = crate::services::project_store::project_lifecycle::read_workspace_with_check(
        root,
        &super::operations::checkpoint,
    )?;
    let target = original["document_id"]
        .as_str()
        .or(original["loaded_document"]["document_id"].as_str())
        .ok_or("target_required")?
        .to_owned();
    let story = original["story_id"]
        .as_str()
        .or(original["loaded_document"]["story_id"].as_str())
        .ok_or("target_required")?;
    let super::memory_scope::Snapshot {
        allowed,
        catalog,
        catalog_omitted,
        world,
        included,
        omitted,
        mut blockers,
        evidence,
        required_bytes: mut total,
    } = super::memory_scope::freeze(
        root,
        &workspace,
        &request.scope,
        &mut input,
        story,
        &target,
        profile.context_limit,
    )?;
    if request.workflow == "chat" {
        input["model_profile_id"] = json!(profile.id);
    }
    if request.scope.writing_guides.is_some() && request.workflow == "continuity" {
        return Err("invalid_scope".into());
    }
    // Preserve the local scope selector when an example needs another permission.
    // A blocked projection can neither send the prompt nor silently omit a guide.
    let writing_guidance = if request.scope.confirmed_only && request.scope.writing_guides.is_some()
    {
        blockers.push(
            "Remove writing guides before using confirmed knowledge only, or turn that filter off."
                .into(),
        );
        None
    } else {
        match super::writing_guides::resolve(root, &workspace, &request.scope, &allowed, &input) {
            Ok(text) => (!text.is_empty()).then_some(text),
            Err(error) if matches!(error.as_str(), "cancelled" | "deadline_exceeded") => {
                return Err(error);
            }
            Err(error) => {
                blockers.push(super::writing_guides::blocker(&error).into());
                None
            }
        }
    };
    if request.scope.confirmed_only && !reuse.is_null() {
        blockers.push(
            "Start a request without reused output, or turn off confirmed knowledge only.".into(),
        );
    }
    // The local guide verifier needed the full snapshots. Only a document listed in
    // the reviewed roster may now remain available as a full-body tool result. The
    // continuity planner also derives its chapter titles from these snapshots.
    if let Some(snapshots) = input["loaded_context_documents"].as_array_mut() {
        snapshots.retain(|snapshot| {
            catalog.iter().any(|doc| {
                snapshot["story_id"] == doc.story_id && snapshot["document_id"] == doc.document_id
            })
        });
    }
    let digest = fingerprint(&(
        &request.workflow,
        &request.session_id,
        // Only the filtered request is actionable. Hidden drafts and restricted
        // history may change independently without disclosing their existence.
        &request.scope,
        &profile,
        &input,
        &included,
        &blockers,
        &catalog,
        &world,
        &evidence,
        &writing_guidance,
    ))?;
    total = total
        .saturating_add(reuse_bytes)
        .saturating_add(writing_guidance.as_ref().map_or(0, String::len))
        .saturating_add(input["question"].as_str().map_or(0, str::len))
        .saturating_add(input["instruction"].as_str().map_or(0, str::len));
    use crate::models::context::OutputClass;
    let class = match request.workflow.as_str() {
        "chat" => OutputClass::Chat,
        "continuity" => OutputClass::Analysis,
        _ => OutputClass::Selection,
    };
    let required = super::budget::plan_budget(profile.context_limit, total, class, None);
    // Partitioning can shrink the active target, never a required document. Check
    // pins on their own before offering an automatic route for an oversized target.
    let pins = evidence
        .candidates
        .iter()
        .filter(|c| super::budget::required(c))
        .cloned()
        .collect::<Vec<_>>();
    if request.workflow != "chat" && !pins.is_empty()
        && super::budget::plan_budget(
            profile.context_limit,
            super::budget::evidence_block(&pins).len(),
            class,
            None,
        )
        .shortfall
            > 0
    {
        blockers.push("Required pins leave no room for a response. Remove a pin or choose a larger context window.".into());
    }
    // Use the renderer's same bounded, normalized turns, after source restrictions
    // and explicit reuse have removed any unauthorized history. The final prompt
    // can still drop oldest turns for budget, never append older ones.
    let history = if let Some(turns) = input.get("conversation_turns") {
        let turns: Vec<crate::models::ai_harness_assistant_chat::AssistantConversationTurn> =
            serde_json::from_value(turns.clone()).map_err(|_| "invalid_ai_request")?;
        super::assistant_chat::selected_conversation_messages(&turns, profile.context_limit)
    } else {
        Vec::new()
    };
    for turn in &history {
        total = total
            .saturating_add(8)
            .saturating_add(turn.role.len())
            .saturating_add(turn.content.len());
    }
    total = total.saturating_add(
        evidence
            .candidates
            .iter()
            .filter(|c| !super::budget::required(c))
            .map(|c| c.content.len() + c.title.len() + c.reason.len())
            .sum::<usize>(),
    );
    let plan = super::budget::plan_budget(profile.context_limit, total, class, None);
    let split = request.workflow == "continuity"
        && super::large_task_routing::profile_uses_large_task_decomposition(&profile);
    let mut route = if split { "automatic" } else { "direct" }.to_owned();
    let mut routes = match (split, required.shortfall) {
        (true, 0) => vec!["automatic", "direct"],
        (true, _) => vec!["automatic"],
        _ => vec!["direct"],
    };
    let project_id = workspace.project_id.clone();
    let mut chat_sections = 0;
    let mut direct_budget = None;
    let budget = if request.workflow == "chat" {
        let chat = chat_budget::plan(
            &input, workspace, &profile, &request.scope, &catalog, &evidence,
            writing_guidance.as_deref(), &mut blockers,
        )?;
        route = chat.default_route.into();
        routes = chat.routes;
        chat_sections = chat.sections;
        if let Some(automatic) = chat.automatic {
            direct_budget = Some(chat.direct);
            automatic
        } else {
            chat.direct
        }
    } else {
        if let Err(reason) = super::large_task_routing::route_by_budget(&required, split) {
            blockers.push(reason);
        }
        json!({"estimated":true,"input_tokens":total,"output_tokens":plan.minimum,
            "margin":plan.margin,"shortfall":plan.shortfall})
    };
    let summary = json!({
        "catalog":catalog,"catalog_omitted":catalog_omitted,
        "destination":profile.model_service_address,"model":profile.model_name,"context_limit":profile.context_limit,
        "settings":{"request_mode":profile.request_mode,"sampling_mode":input["sampling_mode"],
            "editing":profile.temperature_defaults.editing,"analysis":profile.temperature_defaults.analysis,
            "drafting":profile.temperature_defaults.drafting,"structured":profile.supports_json_response_format,
            "decomposition":profile.decomposition_enabled},
        "included":included,"omitted":omitted,"blockers":blockers,"routes":routes,
        "selection":evidence.selection,
        "creative":input["creative"],
        "history":history.iter().map(|turn|json!({
            "role":turn.role,
            "text":turn.content.strip_prefix("Previous chat turn:\n").unwrap_or(&turn.content)
        })).collect::<Vec<_>>(),
        "writing_guidance":writing_guidance.as_ref().map(|text|json!({"text":text})),
        "continuation":(request.workflow=="continue").then(||json!({
            "max_words":input["max_words"],"include_following":input["include_following"],
        })),
        "target_warning":evidence.target_warning,
        "active_text":if evidence.selection.is_none() && request.scope.temporal.as_ref().is_some_and(|p| p.mode == "scene") {
            input["loaded_document"]["content"].as_str()
        } else { None },
        "evidence":evidence.anchors.iter().zip(&evidence.candidates).map(|(anchor,c)|json!({"anchor":anchor,"reason":c.reason})).collect::<Vec<_>>(),
        "temporal":request.scope.temporal,
        "budget":budget, "direct_budget":direct_budget,
        "expires_in_ms":PREVIEW_MS
    });
    Ok(Projection {
        chat_sections,
        writing_guidance,
        digest,
        project_id,
        profile,
        input,
        allowed,
        target,
        summary,
        route,
        catalog,
        world,
        evidence,
    })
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
    let scene = ticket.scope.temporal.clone().unwrap_or_default();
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
    let expires_ms = ticket.expires_ms();
    if now_ms() >= expires_ms {
        return Err("preview_expired".into());
    }
    // Narrow the pinned settings only after validating the original saved profile.
    let section_targets = if token.route == "direct" {
        chat_budget::select_direct(&mut view.profile);
        0
    } else if workflow == "continuity" {
        let audit = serde_json::from_value(view.input.clone()).map_err(|_| "invalid_ai_request")?;
        PLANNING_SCENE.sync_scope(scene.clone(), || {
            crate::services::continuity::continuity_audit::planned_audit_targets_with_candidates(
                &audit,
                &view.profile,
                &view.world,
                &view.evidence.candidates,
            )
        })?
    } else {
        // project() just re-rendered the selected split plan against the current snapshot.
        view.chat_sections
    };
    let approved = Approved {
        writing_guidance: view.writing_guidance,
        section_targets,
        scene,
        confirmed_only: ticket.scope.confirmed_only,
        project_id: view.project_id,
        operation_id: token.operation_id,
        session_id: ticket.session_id,
        profile: view.profile,
        catalog: view.catalog,
        world: view.world,
        evidence: view.evidence,
        allowed: view.allowed,
        target_id: view.target,
        route: token.route,
        expires_ms,
    };
    Ok((approved, serde_json::from_value(view.input).map_err(|_| "invalid_ai_request")?))
}
