// Implements local project-file behavior for Project lifecycle. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

use super::atomic_write::{
    check_version, disk_version, read_consistent, read_consistent_bound, SaveTransaction,
};
use super::backup::{publish, redirected};
use crate::models::manuscript_document::ManuscriptDocument;
use crate::models::project::Project;
use crate::models::project_manifest::ProjectManifest;
use crate::models::project_workspace::{
    ProjectDocumentContent, ProjectOpenDocumentTab, ProjectWorkspace,
};
use crate::models::story::Story;
use crate::services::revisions::revision_history::{manuscript_target, stage_revision};
use crate::services::world_store::create_world_categories::category_snapshot;
use crate::services::world_store::create_world_entries::read_world_entries;

use super::json_store::{read_json, write_json};
use super::manifest_repository::{manifest_path, read_manifest, write_manifest};
use super::path_safety::join_project_path;
use super::workspace_state::{WorkspaceState, WorkspaceStateTab};

/// Defines the FORMAT VERSION constant used by Project lifecycle.
const FORMAT_VERSION: &str = "1.0.0";

/// Publish one complete project. The destination never exposes a partially written first chapter.
pub fn create_project(parent: impl AsRef<Path>, name: &str) -> Result<Project, String> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err("Project name is required".to_string());
    }

    let parent = parent.as_ref();
    let folder = safe_project_dir_name(trimmed_name);
    let root = parent.join(&folder);
    if fs::symlink_metadata(&root).is_ok() {
        return Err("Project directory already exists".to_string());
    }
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let destination = parent.canonicalize().map_err(|error| error.to_string())?.join(folder);

    let project_id = Uuid::new_v4();
    let now = now_rfc3339();
    let story_id = "story-main".to_string();
    let document_id = "chapter-1".to_string();
    let manifest = ProjectManifest {
        format_version: FORMAT_VERSION.to_string(),
        id: project_id.to_string(),
        name: trimmed_name.to_string(),
        created_at: now.clone(),
        updated_at: now,
        active_story_id: Some(story_id.clone()),
        active_document_id: Some(document_id.clone()),
        is_test_artifact: false,
    };

    // The early collision check only improves the error message. The final directory rename
    // must refuse an occupied destination even when two creators pass that check together.
    publish(&destination, |stage| {
        ensure_project_layout(stage)?;
        write_default_files(stage)?;
        write_initial_story(stage, &manifest.id, trimmed_name, &story_id, &document_id)?;
        write_manifest(stage, &manifest)
    })?;

    Ok(project_from_manifest(root, manifest, project_id))
}

/// Reject redirected layout and malformed owners before creating folders or replaying saves.
pub fn open_project(root: impl AsRef<Path>) -> Result<Project, String> {
    let root = root.as_ref();
    let invalid = "The selected folder is not a StoryWriter project.";
    // A trailing slash can make symlink_metadata follow the final link on Unix.
    let selected: PathBuf = root.components().collect();
    if !layout_entry(&selected, true)? {
        return Err(invalid.into());
    }
    let resolved = root.canonicalize().map_err(|_| invalid)?;
    if !layout_entry(&manifest_path(&resolved), false)? {
        return Err(invalid.into());
    }
    let manifest = read_manifest(&resolved).map_err(|_| invalid)?;

    if manifest.format_version != FORMAT_VERSION {
        return Err(format!(
            "Unsupported StoryWriter project format {}. Expected {}.",
            manifest.format_version, FORMAT_VERSION
        ));
    }

    let project_id = Uuid::parse_str(&manifest.id)
        .map_err(|_| "Project manifest has an invalid project id.".to_string())?;
    ensure_project_layout(&resolved)?;
    // Either journal can repair the selected owner. Bind both recovery and the resulting
    // snapshot to the validated identity rather than trusting the next manifest on disk.
    let manifest = read_consistent_bound(root, &manifest.id, &resolved, || read_manifest(root))?;

    // Older recovery logs contained provider text without an expiry. Cleanup failure must
    // never prevent access to the manuscript. Capture management also reports it on access.
    if let Err(reason) = crate::services::ai_harness::trace_writer::purge_legacy(&resolved) {
        tracing::warn!("{reason}");
    }

    Ok(project_from_manifest(root.to_path_buf(), manifest, project_id))
}

/// Implements the read workspace operation for Project lifecycle.
pub fn read_workspace(root: impl AsRef<Path>) -> Result<ProjectWorkspace, String> {
    read_workspace_with_check(root.as_ref(), &|| Ok(()))
}

/// Use the same inventory and identity rules for interruptible desktop searches.
pub(crate) fn read_workspace_with_check(
    root: &Path,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<ProjectWorkspace, String> {
    check()?;
    // Opt-in phase measurements contain no paths, titles or manuscript content.
    let timing = std::env::var_os("STORYWRITER_TRACE_OPEN")
        .filter(|v| v == "1")
        .map(|_| std::time::Instant::now());
    let manifest = read_manifest(root)?;
    let mut stories = Vec::new();
    let mut documents = Vec::new();
    let stories_root = root.join("stories");

    if stories_root.exists() {
        for entry in fs::read_dir(&stories_root).map_err(|error| error.to_string())? {
            check()?;
            let entry = entry.map_err(|error| error.to_string())?;
            if !entry.path().is_dir() {
                continue;
            }
            let story_file = entry.path().join("story.json");
            if story_file.exists() {
                let content = fs::read_to_string(&story_file).map_err(|error| error.to_string())?;
                let story: Story =
                    serde_json::from_str(&content).map_err(|error| error.to_string())?;
                documents.extend(read_story_documents(root, &story.id, check)?);
                stories.push(story);
            }
        }
    }

    stories.sort_by_key(|story| story.display_order);
    // A restored file can reclaim an occupied order. Project stable, distinct positions
    // without rewriting either chapter on open. Explicit reorder persists the chosen order.
    documents.sort_by(|a, b| {
        (a.display_order, &a.story_id, &a.id).cmp(&(b.display_order, &b.story_id, &b.id))
    });
    let mut previous = std::collections::HashMap::new();
    for document in &mut documents {
        if let Some(last) = previous.insert(document.story_id.clone(), document.display_order) {
            if document.display_order <= last {
                document.display_order =
                    last.checked_add(1).ok_or("Chapter order exceeds its supported range.")?;
                previous.insert(document.story_id.clone(), document.display_order);
            }
        }
    }
    let stories_done = timing.map(|t| t.elapsed());
    let (world_categories, category_bytes) = category_snapshot(root)?;
    let world_entries =
        crate::services::world_store::create_world_entries::read_entries_with_check(root, check)?;
    let world_done = timing.map(|t| t.elapsed());
    // Projecting links is read-only. Never rewrite author files during a refresh.
    for document in documents.iter_mut().filter(|doc| !doc.entity_links.is_empty()) {
        check()?;
        let body =
            manuscript_metadata_path(root, &document.story_id, &document.id)?.with_extension("md");
        if let Ok(content) = fs::read_to_string(body) {
            crate::services::context::inline_entity_links::resolve_links(
                document,
                &manifest.id,
                &content,
                &content,
                &world_entries,
            );
        } else {
            for link in &mut document.entity_links {
                link.status = "missing".into();
            }
        }
    }
    let (calendar, calendar_bytes) =
        crate::services::world_store::calendar_configuration::calendar_snapshot(root)?;
    let timeline_events =
        crate::services::world_store::timeline_events::read_timeline_events(root)?;
    // Session state is a convenience. Keep structural operations strict, but allow a safe
    // read of healthy writing even when this one file cannot be parsed or opened.
    let (workspace_state, session_warning) = match read_workspace_state(root) {
        Ok(state) => (state, None),
        Err(error) => (
            WorkspaceState::default(),
            Some(format!(
                "Opened without the saved tabs. The damaged workspace-state.json will be preserved before repair. {error}"
            )),
        ),
    };
    let open_tabs = workspace_open_tabs(&workspace_state);
    if let (Some(start), Some(stories), Some(world)) = (timing, stories_done, world_done) {
        eprintln!(
            "workspace stories_ms={} world_ms={} links_and_session_ms={}",
            stories.as_millis(),
            (world - stories).as_millis(),
            (start.elapsed() - world).as_millis()
        );
    }
    let active_tab_id = workspace_state
        .active_tab_id
        .filter(|active_tab_id| open_tabs.iter().any(|tab| tab.id == *active_tab_id));

    Ok(ProjectWorkspace {
        project_id: manifest.id,
        project_name: manifest.name,
        root_path: root.to_string_lossy().to_string(),
        resolved_root: fs::canonicalize(root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .into_owned(),
        active_story_id: manifest.active_story_id,
        active_document_id: manifest.active_document_id,
        active_tab_id,
        open_tabs,
        tabs_initialized: workspace_state.tabs_initialized,
        session_warning,
        stories,
        documents,
        world_categories,
        world_categories_version: disk_version(&[category_bytes.as_deref()]),
        world_entries,
        calendar,
        calendar_version: disk_version(&[calendar_bytes.as_deref()]),
        timeline_events,
    })
}

/// Implements the read active document operation for Project lifecycle.
pub fn read_active_document(
    root: impl AsRef<Path>,
) -> Result<Option<ProjectDocumentContent>, String> {
    let root = root.as_ref();
    // The manifest already carries both qualified IDs. A second catalog scan puts
    // unrelated chapter and world metadata on the critical path to the first keystroke.
    read_consistent(root, || {
        let manifest = read_manifest(root)?;
        let (Some(story), Some(document)) = (manifest.active_story_id, manifest.active_document_id)
        else {
            return Ok(None);
        };
        read_document_locked(root, &story, &document).map(Some)
    })
}

/// Implements the read document operation for Project lifecycle.
pub fn read_document(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
) -> Result<ProjectDocumentContent, String> {
    let root = root.as_ref();
    read_consistent(root, || read_document_locked(root, story_id, document_id))
}

/// A chapter needs only its explicitly referenced world identities. Never follow a path
/// supplied by link metadata or substitute a different entry whose display name matches.
fn linked_entries(
    root: &Path,
    document: &ManuscriptDocument,
) -> Vec<crate::models::world_entry::WorldEntry> {
    let dir = root.join("world/entries");
    let Ok(resolved) = fs::canonicalize(root) else { return Vec::new() };
    if !fs::canonicalize(&dir).is_ok_and(|path| path == resolved.join("world/entries")) {
        return Vec::new();
    }
    let mut seen = std::collections::HashSet::new();
    document
        .entity_links
        .iter()
        .filter_map(|link| {
            let id = link.entry_id.as_str();
            if id.is_empty() || id.contains(['/', '\\', ':']) || !seen.insert(id) {
                return None;
            }
            let path = dir.join(format!("{id}.json"));
            if path.is_symlink() {
                return None;
            }
            let entry: crate::models::world_entry::WorldEntry =
                super::json_store::read_json(path).ok()?;
            (entry.id == id).then_some(entry)
        })
        .collect()
}

/// A caller holding a shared read or exclusive write lock must never acquire it recursively.
pub(crate) fn read_document_locked(
    root: &Path,
    story_id: &str,
    document_id: &str,
) -> Result<ProjectDocumentContent, String> {
    let raw = fs::read_to_string(manuscript_metadata_path(root, story_id, document_id)?)
        .map_err(|e| e.to_string())?;
    let mut metadata: ManuscriptDocument = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let content_path = join_project_path(root, &metadata.content_path)?;
    if metadata.id != document_id
        || metadata.story_id != story_id
        || content_path
            != manuscript_metadata_path(root, story_id, document_id)?.with_extension("md")
    {
        return Err("Document identity mismatch.".into());
    }
    let content = fs::read_to_string(content_path).map_err(|error| error.to_string())?;
    if !metadata.entity_links.is_empty() {
        let entries = linked_entries(root, &metadata);
        crate::services::context::inline_entity_links::resolve_links(
            &mut metadata,
            &read_manifest(root)?.id,
            &content,
            &content,
            &entries,
        );
    }

    Ok(ProjectDocumentContent {
        disk_version: Some(disk_version(&[Some(&raw), Some(&content)])),
        story_id: story_id.to_string(),
        document_id: document_id.to_string(),
        title: metadata.title,
        word_count: word_count(&content),
        scene_count: scene_count(&content),
        content,
        entity_links: metadata.entity_links,
        last_saved_at: metadata.last_saved_at,
    })
}

/// Implements the save workspace open tabs operation for Project lifecycle.
pub fn save_workspace_open_tabs(
    root: impl AsRef<Path>,
    open_tabs: Vec<ProjectOpenDocumentTab>,
    active_tab_id: Option<String>,
) -> Result<ProjectWorkspace, String> {
    persist_open_tabs(root.as_ref(), open_tabs, active_tab_id)?;
    read_workspace(root)
}

/// Acknowledge the normalized active tab after both session and manifest writes succeed.
/// The desktop caller already holds a workspace and doesn't need another full catalog scan.
pub fn persist_open_tabs(
    root: impl AsRef<Path>,
    open_tabs: Vec<ProjectOpenDocumentTab>,
    active_tab_id: Option<String>,
) -> Result<Option<String>, String> {
    let root = root.as_ref();
    // Tab changes share the project manifest with chapter operations. Hold the editor lock
    // across both session and manifest updates so another writer cannot lose its selection.
    let _guard = SaveTransaction::begin(root)?;
    let mut normalized_tabs = Vec::new();
    let state_path = workspace_state_path(root);
    let original = match fs::read(&state_path) {
        Ok(bytes) => match serde_json::from_slice::<WorkspaceState>(&bytes) {
            Ok(state) => state,
            Err(_) => {
                // Never truncate the damaged record or reuse a previous rescue file.
                use std::io::Write;
                let rescue = root.join(format!("workspace-state.damaged-{}.json", Uuid::new_v4()));
                let mut file = fs::File::create_new(&rescue).map_err(|error| error.to_string())?;
                file.write_all(&bytes)
                    .and_then(|()| file.sync_all())
                    .map_err(|error| error.to_string())?;
                WorkspaceState::default()
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => WorkspaceState::default(),
        Err(error) => return Err(error.to_string()),
    };

    for tab in open_tabs {
        let kind = normalized_tab_kind(&tab.kind);
        if kind == "world_entry" {
            let Some(entry_id) = tab.entry_id.as_deref().map(str::trim).filter(|id| !id.is_empty())
            else {
                continue;
            };
            if !original.open_tabs.iter().any(|old| old.entry_id.as_deref() == Some(entry_id))
                && !read_world_entries(root)?.iter().any(|entry| entry.id == entry_id)
            {
                continue;
            }
            if normalized_tabs.iter().any(|existing: &WorkspaceStateTab| {
                existing.kind == "world_entry" && existing.entry_id.as_deref() == Some(entry_id)
            }) {
                continue;
            }
            normalized_tabs.push(WorkspaceStateTab {
                kind: "world_entry".to_string(),
                story_id: String::new(),
                document_id: String::new(),
                entry_id: Some(entry_id.to_string()),
            });
        } else {
            let story_id = tab.story_id.trim();
            let document_id = tab.document_id.trim();
            if story_id.is_empty() || document_id.is_empty() {
                continue;
            }
            // A saved tab may be temporarily unavailable. Keep its qualified identity so the
            // client can retry it later, while still validating newly requested identities.
            if !original.open_tabs.iter().any(|old| {
                old.kind == "manuscript"
                    && old.story_id == story_id
                    && old.document_id == document_id
            }) {
                read_document_metadata(root, story_id, document_id)?;
            }
            if normalized_tabs.iter().any(|existing: &WorkspaceStateTab| {
                existing.kind == "manuscript"
                    && existing.story_id == story_id
                    && existing.document_id == document_id
            }) {
                continue;
            }
            normalized_tabs.push(WorkspaceStateTab {
                kind: "manuscript".to_string(),
                story_id: story_id.to_string(),
                document_id: document_id.to_string(),
                entry_id: None,
            });
        }
    }

    let normalized_active_tab_id = active_tab_id.filter(|active| {
        normalized_tabs.iter().any(|tab| workspace_tab_id(tab).as_deref() == Some(active.as_str()))
    });

    if !original.tabs_initialized
        || original.open_tabs != normalized_tabs
        || original.active_tab_id != normalized_active_tab_id
    {
        write_workspace_state(
            root,
            &WorkspaceState {
                open_tabs: normalized_tabs.clone(),
                active_tab_id: normalized_active_tab_id.clone(),
                tabs_initialized: true,
                last_workspace_mode: original.last_workspace_mode.or_else(|| Some("files".into())),
            },
        )?;
    }

    let mut manifest = read_manifest(root)?;
    let previous = (manifest.active_story_id.clone(), manifest.active_document_id.clone());
    if let Some(active_tab_id) = &normalized_active_tab_id {
        if let Some(tab) = normalized_tabs
            .iter()
            .find(|tab| workspace_tab_id(tab).as_deref() == Some(active_tab_id.as_str()))
        {
            if tab.kind == "manuscript" {
                manifest.active_story_id = Some(tab.story_id.clone());
                manifest.active_document_id = Some(tab.document_id.clone());
            } else {
                manifest.active_story_id = None;
                manifest.active_document_id = None;
            }
        }
    } else {
        manifest.active_story_id = None;
        manifest.active_document_id = None;
    }
    if previous.0 != manifest.active_story_id || previous.1 != manifest.active_document_id {
        write_manifest(root, &manifest)?;
    }

    Ok(normalized_active_tab_id)
}

/// Implements the focus document operation for Project lifecycle.
pub fn focus_document(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
) -> Result<ProjectDocumentContent, String> {
    let root = root.as_ref();
    let _guard = SaveTransaction::begin(root)?;
    let document = read_document_locked(root, story_id, document_id)?;
    let mut manifest = read_manifest(root)?;
    if manifest.active_story_id.as_deref() == Some(story_id)
        && manifest.active_document_id.as_deref() == Some(document_id)
    {
        return Ok(document);
    }
    manifest.active_story_id = Some(story_id.to_string());
    manifest.active_document_id = Some(document_id.to_string());
    manifest.updated_at = now_rfc3339();
    write_manifest(root, &manifest)?;
    Ok(document)
}

/// Implements the read workspace state operation for Project lifecycle.
pub fn read_workspace_state(root: impl AsRef<Path>) -> Result<WorkspaceState, String> {
    let path = workspace_state_path(root);
    if !path.exists() {
        return Ok(WorkspaceState::default());
    }
    read_json(path)
}

/// Implements the write workspace state operation for Project lifecycle.
pub fn write_workspace_state(root: impl AsRef<Path>, state: &WorkspaceState) -> Result<(), String> {
    write_json(workspace_state_path(root), state)
}

/// Keep saved identities in order even if an individual file is temporarily missing.
fn workspace_open_tabs(state: &WorkspaceState) -> Vec<ProjectOpenDocumentTab> {
    state
        .open_tabs
        .iter()
        .filter_map(|tab| {
            Some(ProjectOpenDocumentTab {
                id: workspace_tab_id(tab)?,
                kind: normalized_tab_kind(&tab.kind).to_string(),
                story_id: tab.story_id.clone(),
                document_id: tab.document_id.clone(),
                entry_id: tab.entry_id.clone(),
            })
        })
        .collect()
}

/// Implements the document tab id operation for Project lifecycle.
fn document_tab_id(story_id: &str, document_id: &str) -> String {
    format!("{story_id}:{document_id}")
}

/// Implements the world entry tab id operation for Project lifecycle.
fn world_entry_tab_id(entry_id: &str) -> String {
    format!("world-entry:{entry_id}")
}

/// Implements the workspace tab id operation for Project lifecycle.
fn workspace_tab_id(tab: &WorkspaceStateTab) -> Option<String> {
    if normalized_tab_kind(&tab.kind) == "world_entry" {
        return tab.entry_id.as_deref().map(world_entry_tab_id);
    }
    Some(document_tab_id(&tab.story_id, &tab.document_id))
}

/// Implements the normalized tab kind operation for Project lifecycle.
fn normalized_tab_kind(kind: &str) -> &str {
    if kind == "world_entry" {
        "world_entry"
    } else {
        "manuscript"
    }
}

/// Implements the workspace state path operation for Project lifecycle.
fn workspace_state_path(root: impl AsRef<Path>) -> std::path::PathBuf {
    root.as_ref().join("workspace-state.json")
}

/// Implements the save document operation for Project lifecycle.
pub fn save_document(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
    content: &str,
) -> Result<ProjectDocumentContent, String> {
    save_document_with_title(root, story_id, document_id, content, None)
}

/// Implements the save document with title operation for Project lifecycle.
pub fn save_document_with_title(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
    content: &str,
    title: Option<&str>,
) -> Result<ProjectDocumentContent, String> {
    save_document_with_title_and_revision_source(
        root,
        story_id,
        document_id,
        content,
        title,
        "manual",
        "Saved manuscript document",
    )
}

/// Implements the save document with title and revision source operation for Project
/// lifecycle.
pub fn save_document_with_title_and_revision_source(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
    content: &str,
    title: Option<&str>,
    revision_source: &str,
    revision_summary: &str,
) -> Result<ProjectDocumentContent, String> {
    save_versioned_document(
        root,
        story_id,
        document_id,
        content,
        title,
        revision_source,
        revision_summary,
        None,
    )
}

/// Guard both metadata and body against the editor's immutable open or last-save snapshot.
#[allow(clippy::too_many_arguments)]
pub fn save_versioned_document(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
    content: &str,
    title: Option<&str>,
    revision_source: &str,
    revision_summary: &str,
    expected: Option<&str>,
) -> Result<ProjectDocumentContent, String> {
    save_document_internal(
        root,
        story_id,
        document_id,
        content,
        title,
        Some((revision_source, revision_summary)),
        expected,
    )
    .map(|(saved, _)| saved)
}

/// Implements the save document with title without revision operation for Project lifecycle.
pub fn save_document_with_title_without_revision(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
    content: &str,
    title: Option<&str>,
) -> Result<ProjectDocumentContent, String> {
    save_document_internal(root, story_id, document_id, content, title, None, None)
        .map(|(saved, _)| saved)
}

/// Restores need the precise revision committed with the body, even if another save follows.
pub(crate) fn save_document_internal(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
    content: &str,
    title: Option<&str>,
    revision_context: Option<(&str, &str)>,
    expected: Option<&str>,
) -> Result<(ProjectDocumentContent, Option<crate::models::revision::Revision>), String> {
    save_document_bound(
        root.as_ref(),
        story_id,
        document_id,
        content,
        title,
        revision_context,
        expected,
        None,
    )
}

/// Keep the desktop's reviewed project identity alongside its exact chapter version.
#[allow(clippy::too_many_arguments)]
pub(crate) fn save_document_bound(
    root: &Path,
    story_id: &str,
    document_id: &str,
    content: &str,
    title: Option<&str>,
    revision_context: Option<(&str, &str)>,
    expected: Option<&str>,
    owner: Option<(&str, &Path)>,
) -> Result<(ProjectDocumentContent, Option<crate::models::revision::Revision>), String> {
    let mut tx = match owner {
        Some((id, resolved)) => SaveTransaction::begin_bound(root, id, resolved)?,
        None => SaveTransaction::begin(root)?,
    };
    let metadata_path = manuscript_metadata_path(root, story_id, document_id)?;
    let raw = fs::read_to_string(&metadata_path).map_err(|e| e.to_string())?;
    let mut metadata: ManuscriptDocument = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if metadata.id != document_id || metadata.story_id != story_id {
        return Err("Document identity mismatch.".into());
    }
    let previous_title = metadata.title.clone();
    let now = now_rfc3339();

    if let Some(title) = title {
        let title = title.trim();
        if title.is_empty() {
            return Err("Document title is required before saving manuscript text.".to_string());
        }
        metadata.title = title.to_string();
    }

    let content_path = join_project_path(root, &metadata.content_path)?;
    if content_path != metadata_path.with_extension("md") {
        return Err("Document body path mismatch.".into());
    }
    let previous_content = fs::read_to_string(&content_path).map_err(|e| e.to_string())?;
    let actual = disk_version(&[Some(&raw), Some(&previous_content)]);
    if let Some(before) = expected.filter(|before| *before != actual) {
        // Retry may follow a compare that already completed the interrupted publication.
        // A matching body on its own would also accept unrelated metadata or history.
        if previous_content == content
            && previous_title == metadata.title
            && tx.replayed_version(&[&metadata_path, &content_path], before, &actual)
        {
            let saved = read_document_locked(root, story_id, document_id)?;
            check_version(Some(&actual), saved.disk_version.as_deref().unwrap_or_default())?;
            tx.check_owner()?;
            return Ok((saved, None));
        }
    }
    check_version(expected, &actual)?;
    // Save, restoration and accepted edits share this transaction. Preserve unresolved
    // anchors so restoring a previous quotation can recover the original binding.
    if !metadata.entity_links.is_empty() {
        let entries = linked_entries(root, &metadata);
        crate::services::context::inline_entity_links::resolve_links(
            &mut metadata,
            &read_manifest(root)?.id,
            &previous_content,
            content,
            &entries,
        );
    }
    metadata.word_count = word_count(content);
    metadata.scene_count = scene_count(content);
    metadata.updated_at = now.clone();
    metadata.last_saved_at = Some(now);
    // Preserve optional fields from compatible tools while replacing only owned metadata.
    let mut retained: serde_json::Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    crate::services::document_store::scene_records::reconcile(
        &mut retained,
        &previous_content,
        content,
    );
    let mut owned = serde_json::to_value(&metadata).map_err(|e| e.to_string())?;
    owned["entity_links"] = crate::services::context::inline_entity_links::patched_links(
        &retained,
        &metadata.entity_links,
    )?;
    let fields = retained.as_object_mut().ok_or("Expected chapter metadata object.")?;
    fields.extend(owned.as_object().ok_or("Invalid chapter metadata.")?.clone());
    let updated =
        format!("{}\n", serde_json::to_string_pretty(&retained).map_err(|e| e.to_string())?);
    let version = disk_version(&[Some(&updated), Some(content)]);
    tx.stage(&content_path, Some(previous_content.clone()), content.to_owned())?;
    tx.stage(&metadata_path, Some(raw), updated)?;
    let mut revision = None;
    if let Some((source, summary)) = revision_context {
        let target = manuscript_target(story_id, document_id, &previous_title);
        if (previous_content != content || previous_title != metadata.title)
            && crate::services::revisions::revision_history::milestone_due(root, &target, source)?
        {
            revision =
                Some(stage_revision(&mut tx, root, target, source, summary, &previous_content)?);
        }
    }
    tx.commit()?;
    Ok((
        ProjectDocumentContent {
            disk_version: Some(version),
            story_id: story_id.to_string(),
            document_id: document_id.to_string(),
            title: metadata.title,
            content: content.to_string(),
            word_count: metadata.word_count,
            scene_count: metadata.scene_count,
            entity_links: metadata.entity_links,
            last_saved_at: metadata.last_saved_at,
        },
        revision,
    ))
}

/// Implements the project from manifest operation for Project lifecycle.
fn project_from_manifest(root: PathBuf, manifest: ProjectManifest, project_id: Uuid) -> Project {
    Project {
        id: project_id,
        path: root.to_string_lossy().to_string(),
        name: manifest.name.clone(),
        metadata: json!({
            "format_version": manifest.format_version,
            "active_story_id": manifest.active_story_id,
            "active_document_id": manifest.active_document_id,
            "is_test_artifact": manifest.is_test_artifact,
        }),
    }
}

/// Missing layout entries are allowed for older projects. A link (including a dangling one)
/// or an unexpected file type must never be treated as a missing directory to repair.
fn layout_entry(path: &Path, directory: bool) -> Result<bool, String> {
    let invalid = "A project path is linked, inaccessible or has the wrong type. Choose a regular local project folder.";
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(_) => return Err(invalid.into()),
    };
    let expected = if directory { meta.is_dir() } else { meta.is_file() };
    if !expected || redirected(&meta) {
        return Err(invalid.into());
    }
    Ok(true)
}

/// Inspect every existing parent before creating the first missing directory. The caller
/// supplies an absolute, resolved root. Parents precede their children in both passes.
fn ensure_project_layout(root: &Path) -> Result<(), String> {
    let mut missing = Vec::new();
    for dir in [
        "stories",
        "world",
        "world/entries",
        "timeline",
        "revisions",
        "revisions/patches",
        "ai",
        "ai/conversations",
        "ai/suggestions",
        "ai/context-plans",
        "ai/traces",
        "harness",
        "harness/scenarios",
        "harness/fixtures",
        "harness/runs",
        "harness/evaluations",
        "harness/reports",
        "exports",
        "cache",
    ] {
        let path = root.join(dir);
        if !layout_entry(&path, true)? {
            missing.push(path);
        }
    }
    // These optional paths are consulted during replay. Leave them absent on a clean open.
    for dir in ["trash", "revisions/repair"] {
        layout_entry(&root.join(dir), true)?;
    }
    for file in
        ["revisions/.pending-editor-save", "revisions/.editor-save.lock", "trash/pending.json"]
    {
        layout_entry(&root.join(file), false)?;
    }
    for path in missing {
        let parent = path.parent().ok_or("Missing project folder.")?;
        if parent.canonicalize().ok().as_deref() != Some(parent) {
            return Err("A project folder changed while opening. Select it again.".into());
        }
        match fs::create_dir(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                // A second opener may have repaired a legacy directory at the same time.
                if !layout_entry(&path, true)? {
                    return Err("A project folder changed while opening. Select it again.".into());
                }
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(())
}

/// Implements the write initial story operation for Project lifecycle.
fn write_initial_story(
    root: impl AsRef<Path>,
    project_id: &str,
    project_name: &str,
    story_id: &str,
    document_id: &str,
) -> Result<(), String> {
    let root = root.as_ref();
    let now = now_rfc3339();
    let story_root = root.join("stories").join(story_id);
    let manuscript_root = story_root.join("manuscript");
    fs::create_dir_all(&manuscript_root).map_err(|error| error.to_string())?;

    let story = Story {
        id: story_id.to_string(),
        project_id: project_id.to_string(),
        name: project_name.to_string(),
        kind: "novel".to_string(),
        status: "draft".to_string(),
        logline: String::new(),
        timeline_anchor: None,
        display_order: 1,
    };
    write_json_file(story_root.join("story.json"), &story)?;

    let markdown_path = format!("stories/{story_id}/manuscript/{document_id}.md");
    let metadata_path = format!("stories/{story_id}/manuscript/{document_id}.json");
    let document = ManuscriptDocument {
        id: document_id.to_string(),
        story_id: story_id.to_string(),
        title: "Chapter 1".to_string(),
        kind: "chapter".to_string(),
        status: "draft".to_string(),
        content_path: markdown_path.clone(),
        metadata_path,
        display_order: 1,
        word_count: 0,
        scene_count: 0,
        entity_links: Vec::new(),
        pinned: false,
        created_at: now.clone(),
        updated_at: now,
        last_saved_at: None,
    };
    fs::write(root.join(markdown_path), "").map_err(|error| error.to_string())?;
    write_json_file(manuscript_root.join(format!("{document_id}.json")), &document)?;
    write_if_missing(story_root.join("outline.json"), "[]\n")?;
    Ok(())
}

/// Read chapter sidecars without loading prose. A malformed chapter must fail the workspace
/// read so a structural change cannot accidentally omit that chapter from its inventory.
fn read_story_documents(
    root: &Path,
    story_id: &str,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<ManuscriptDocument>, String> {
    let manuscript_root = root.join("stories").join(story_id).join("manuscript");
    if !manuscript_root.exists() {
        return Ok(Vec::new());
    }
    super::json_store::read_metadata_folder(&manuscript_root, check, |path| {
        read_json::<ManuscriptDocument>(path).map(Some)
    })
}

/// Implements the read document metadata operation for Project lifecycle.
fn read_document_metadata(
    root: &Path,
    story_id: &str,
    document_id: &str,
) -> Result<ManuscriptDocument, String> {
    let metadata_path =
        root.join("stories").join(story_id).join("manuscript").join(format!("{document_id}.json"));
    let content = fs::read_to_string(metadata_path).map_err(|error| error.to_string())?;
    serde_json::from_str(&content).map_err(|error| error.to_string())
}

/// Project IDs are path components, never absolute paths or relative traversal.
pub(crate) fn manuscript_metadata_path(
    root: &Path,
    story_id: &str,
    document_id: &str,
) -> Result<PathBuf, String> {
    for id in [story_id, document_id] {
        if id.is_empty() || id == "." || id == ".." || id.contains(['/', '\\', ':']) {
            return Err("Invalid manuscript identity.".into());
        }
    }
    Ok(root.join("stories").join(story_id).join("manuscript").join(format!("{document_id}.json")))
}

/// Implements the write json file operation for Project lifecycle.
fn write_json_file<T: serde::Serialize>(path: impl AsRef<Path>, value: &T) -> Result<(), String> {
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the write default files operation for Project lifecycle.
fn write_default_files(root: impl AsRef<Path>) -> Result<(), String> {
    let root = root.as_ref();
    write_if_missing(
        root.join("settings.json"),
        r#"{
  "ai_endpoint_url": "http://localhost:8080",
  "active_theme": "dark",
  "last_project_path": null
}
"#,
    )?;
    write_if_missing(
        root.join("workspace-state.json"),
        r#"{
  "open_tabs": [],
  "active_tab_id": null,
  "tabs_initialized": false,
  "last_workspace_mode": "files"
}
"#,
    )?;
    write_if_missing(
        root.join("calendar.json"),
        r#"{
  "era_name": "Common Era",
  "year_prefix": "",
  "year_suffix": "",
  "present_year": 0,
  "month_names": [],
  "days_per_year": 365,
  "display_format": "year"
}
"#,
    )?;
    write_if_missing(root.join("world/categories.json"), "[]\n")?;
    write_if_missing(root.join("timeline/events.jsonl"), "")?;
    write_if_missing(root.join("revisions/manifest.jsonl"), "")?;
    Ok(())
}

/// Implements the write if missing operation for Project lifecycle.
fn write_if_missing(path: impl AsRef<Path>, contents: &str) -> Result<(), String> {
    let path = path.as_ref();
    if path.exists() {
        return Ok(());
    }
    fs::write(path, contents).map_err(|error| error.to_string())
}

/// Implements the safe project dir name operation for Project lifecycle.
fn safe_project_dir_name(name: &str) -> String {
    let sanitized: String = name
        .trim()
        .chars()
        .map(|ch| match ch {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            ch if ch.is_control() => '-',
            ch => ch,
        })
        .collect();
    let trimmed = sanitized.trim_matches([' ', '.', '-']);
    if trimmed.is_empty() {
        "Untitled Story".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Implements the now rfc3339 operation for Project lifecycle.
pub fn now_rfc3339() -> String {
    let now = OffsetDateTime::now_utc();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    )
}

/// Saves and live metrics share the same author-facing definitions.
pub(crate) use crate::services::document_store::word_and_scene_counts::{scene_count, word_count};

#[cfg(test)]
mod opening_tests;

#[cfg(test)]
mod round_trip_tests {
    use super::*;

    /// Opening the active chapter is independent of unrelated catalogs. Link verification
    /// checks the canonical target once even when the chapter mentions it more than once.
    #[test]
    fn active_chapter_uses_only_its_qualified_document_and_link_targets() {
        let temp = tempfile::tempdir().unwrap();
        let root = PathBuf::from(create_project(temp.path(), "Links").unwrap().path);
        let path = root.join("stories/story-main/manuscript/chapter-1.json");
        let mut chapter: ManuscriptDocument = read_json(&path).unwrap();
        let link = crate::models::entity_link::EntityLink {
            id: "chosen".into(),
            document_id: chapter.id.clone(),
            entry_id: "entry-one".into(),
            range_start: 0,
            range_end: 5,
            text: "Alice".into(),
            anchor: None,
            status: String::new(),
        };
        chapter.entity_links = vec![link.clone(), link];
        write_json(&path, &chapter).unwrap();
        fs::write(path.with_extension("md"), "Alice").unwrap();
        let dir = root.join("world/entries");
        fs::create_dir_all(&dir).unwrap();
        let entry = json!({"id":"entry-one", "project_id":read_manifest(&root).unwrap().id,
            "category_id":"characters", "name":"Alice", "aliases":[], "status":"draft",
            "summary":"", "notes_path":"world/entries/entry-one.md", "pinned":false});
        write_json(dir.join("entry-one.json"), &entry).unwrap();
        write_json(dir.join("unrelated.json"), &entry).unwrap();
        fs::create_dir_all(root.join("stories/unrelated")).unwrap();
        fs::write(root.join("stories/unrelated/story.json"), "{").unwrap();
        assert!(read_workspace(&root).is_err());
        assert_eq!(linked_entries(&root, &chapter).len(), 1);
        let read = || read_active_document(&root).unwrap().unwrap().entity_links[0].status.clone();
        assert_eq!(read(), "verified");
        fs::remove_file(dir.join("entry-one.json")).unwrap();
        assert_eq!(read(), "missing");
    }

    /// Optional sidecar extensions from newer tools must survive an ordinary guarded text edit.
    #[test]
    fn guarded_save_preserves_external_fields_and_exact_body() {
        let tmp = tempfile::tempdir().unwrap();
        let root = PathBuf::from(create_project(tmp.path(), "Fidelity").unwrap().path);
        let path = root.join("stories/story-main/manuscript/chapter-1.json");
        let mut raw: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        raw["extension_data"] = json!({"review":true});
        fs::write(&path, raw.to_string()).unwrap();
        let before = read_document(&root, "story-main", "chapter-1").unwrap();
        let body = "É😀  \r\n\r\n";
        let saved = save_versioned_document(
            &root,
            "story-main",
            "chapter-1",
            body,
            None,
            "manual",
            "test",
            before.disk_version.as_deref(),
        )
        .unwrap();
        let after: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(after["extension_data"], raw["extension_data"]);
        assert_eq!(read_document(&root, "story-main", "chapter-1").unwrap().content, body);
        assert_eq!(saved.content, body);
    }
}
