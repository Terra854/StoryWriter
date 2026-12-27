// Implements local project-file behavior for Project lifecycle. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

use super::atomic_write::{check_version, disk_version, recover_editor_save, SaveTransaction};
use crate::models::manuscript_document::ManuscriptDocument;
use crate::models::project::Project;
use crate::models::project_manifest::ProjectManifest;
use crate::models::project_workspace::{
    ProjectDocumentContent, ProjectOpenDocumentTab, ProjectWorkspace,
};
use crate::models::story::Story;
use crate::models::world_entry::WorldEntry;
use crate::services::revisions::revision_history::{manuscript_target, stage_revision};
use crate::services::world_store::create_world_categories::read_world_categories;
use crate::services::world_store::create_world_entries::read_world_entries;

use super::json_store::{read_json, write_json};
use super::manifest_repository::{read_manifest, write_manifest};
use super::path_safety::join_project_path;
use super::workspace_state::{WorkspaceState, WorkspaceStateTab};

/// Defines the FORMAT VERSION constant used by Project lifecycle.
const FORMAT_VERSION: &str = "1.0.0";

/// Implements the create project operation for Project lifecycle.
pub fn create_project(parent: impl AsRef<Path>, name: &str) -> Result<Project, String> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err("Project name is required".to_string());
    }

    let root = parent.as_ref().join(safe_project_dir_name(trimmed_name));
    if root.exists() {
        return Err("Project directory already exists".to_string());
    }

    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    ensure_project_layout(&root)?;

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

    write_manifest(&root, &manifest)?;
    write_default_files(&root)?;
    write_initial_story(&root, &manifest.id, trimmed_name, &story_id, &document_id)?;

    Ok(project_from_manifest(root, manifest, project_id))
}

/// Implements the open project operation for Project lifecycle.
pub fn open_project(root: impl AsRef<Path>) -> Result<Project, String> {
    let root = root.as_ref();
    let manifest = read_manifest(root)
        .map_err(|_| "The selected folder is not a StoryWriter project.".to_string())?;

    if manifest.format_version != FORMAT_VERSION {
        return Err(format!(
            "Unsupported StoryWriter project format {}. Expected {}.",
            manifest.format_version, FORMAT_VERSION
        ));
    }

    ensure_project_layout(root)?;
    recover_editor_save(root)?;

    // Older recovery logs contained provider text without an expiry. Cleanup failure must
    // never prevent access to the manuscript. Capture management also reports it on access.
    if let Err(reason) = crate::services::ai_harness::trace_writer::purge_legacy(root) {
        tracing::warn!("{reason}");
    }

    let project_id = Uuid::parse_str(&manifest.id)
        .map_err(|_| "Project manifest has an invalid project id.".to_string())?;

    Ok(project_from_manifest(root.to_path_buf(), manifest, project_id))
}

/// Implements the read workspace operation for Project lifecycle.
pub fn read_workspace(root: impl AsRef<Path>) -> Result<ProjectWorkspace, String> {
    let root = root.as_ref();
    let manifest = read_manifest(root)?;
    let mut stories = Vec::new();
    let mut documents = Vec::new();
    let stories_root = root.join("stories");

    if stories_root.exists() {
        for entry in fs::read_dir(&stories_root).map_err(|error| error.to_string())? {
            let entry = entry.map_err(|error| error.to_string())?;
            if !entry.path().is_dir() {
                continue;
            }
            let story_file = entry.path().join("story.json");
            if story_file.exists() {
                let content = fs::read_to_string(&story_file).map_err(|error| error.to_string())?;
                let story: Story =
                    serde_json::from_str(&content).map_err(|error| error.to_string())?;
                documents.extend(read_story_documents(root, &story.id)?);
                stories.push(story);
            }
        }
    }

    stories.sort_by_key(|story| story.display_order);
    documents.sort_by_key(|document| document.display_order);
    let world_categories = read_world_categories(root)?;
    let world_entries = read_world_entries(root)?;
    // Projecting links is read-only. Never rewrite author files during a refresh.
    for document in documents.iter_mut().filter(|doc| !doc.entity_links.is_empty()) {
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
    let calendar = crate::services::world_store::calendar_configuration::read_calendar(root)?;
    let timeline_events =
        crate::services::world_store::timeline_events::read_timeline_events(root)?;
    let workspace_state = read_workspace_state(root)?;
    let open_tabs = workspace_open_tabs(&workspace_state, &documents, &world_entries);
    let active_tab_id = workspace_state
        .active_tab_id
        .filter(|active_tab_id| open_tabs.iter().any(|tab| tab.id == *active_tab_id));

    Ok(ProjectWorkspace {
        project_id: manifest.id,
        project_name: manifest.name,
        root_path: root.to_string_lossy().to_string(),
        active_story_id: manifest.active_story_id,
        active_document_id: manifest.active_document_id,
        active_tab_id,
        open_tabs,
        tabs_initialized: workspace_state.tabs_initialized,
        stories,
        documents,
        world_categories,
        world_entries,
        calendar,
        timeline_events,
    })
}

/// Implements the read active document operation for Project lifecycle.
pub fn read_active_document(
    root: impl AsRef<Path>,
) -> Result<Option<ProjectDocumentContent>, String> {
    let root = root.as_ref();
    let workspace = read_workspace(root)?;
    let Some(active_story_id) = workspace.active_story_id.clone() else {
        return Ok(None);
    };
    let Some(active_document_id) = workspace.active_document_id.clone() else {
        return Ok(None);
    };
    read_document(root, &active_story_id, &active_document_id).map(Some)
}

/// Implements the read document operation for Project lifecycle.
pub fn read_document(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
) -> Result<ProjectDocumentContent, String> {
    let root = root.as_ref();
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
        crate::services::context::inline_entity_links::resolve_links(
            &mut metadata,
            &read_manifest(root)?.id,
            &content,
            &content,
            &read_world_entries(root)?,
        );
    }

    Ok(ProjectDocumentContent {
        disk_version: Some(disk_version(&[Some(&raw), Some(&content)])),
        story_id: story_id.to_string(),
        document_id: document_id.to_string(),
        title: metadata.title,
        content,
        word_count: metadata.word_count,
        scene_count: metadata.scene_count,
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
    let root = root.as_ref();
    let mut normalized_tabs = Vec::new();

    for tab in open_tabs {
        let kind = normalized_tab_kind(&tab.kind);
        if kind == "world_entry" {
            let Some(entry_id) = tab.entry_id.as_deref().map(str::trim).filter(|id| !id.is_empty())
            else {
                continue;
            };
            if !read_world_entries(root)?.iter().any(|entry| entry.id == entry_id) {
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
            read_document_metadata(root, story_id, document_id)?;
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

    write_workspace_state(
        root,
        &WorkspaceState {
            open_tabs: normalized_tabs.clone(),
            active_tab_id: normalized_active_tab_id.clone(),
            tabs_initialized: true,
            last_workspace_mode: Some("files".to_string()),
        },
    )?;

    let mut manifest = read_manifest(root)?;
    if let Some(active_tab_id) = normalized_active_tab_id {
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
    write_manifest(root, &manifest)?;

    read_workspace(root)
}

/// Implements the focus document operation for Project lifecycle.
pub fn focus_document(
    root: impl AsRef<Path>,
    story_id: &str,
    document_id: &str,
) -> Result<ProjectDocumentContent, String> {
    let root = root.as_ref();
    let document = read_document(root, story_id, document_id)?;
    let mut manifest = read_manifest(root)?;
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

/// Implements the workspace open tabs operation for Project lifecycle.
fn workspace_open_tabs(
    state: &WorkspaceState,
    documents: &[ManuscriptDocument],
    world_entries: &[WorldEntry],
) -> Vec<ProjectOpenDocumentTab> {
    state
        .open_tabs
        .iter()
        .filter_map(|tab| {
            if normalized_tab_kind(&tab.kind) == "world_entry" {
                let entry_id = tab.entry_id.as_deref()?;
                if world_entries.iter().any(|entry| entry.id == entry_id) {
                    return Some(ProjectOpenDocumentTab {
                        id: world_entry_tab_id(entry_id),
                        kind: "world_entry".to_string(),
                        story_id: String::new(),
                        document_id: String::new(),
                        entry_id: Some(entry_id.to_string()),
                    });
                }
                return None;
            }

            if documents
                .iter()
                .any(|document| document.story_id == tab.story_id && document.id == tab.document_id)
            {
                Some(ProjectOpenDocumentTab {
                    id: document_tab_id(&tab.story_id, &tab.document_id),
                    kind: "manuscript".to_string(),
                    story_id: tab.story_id.clone(),
                    document_id: tab.document_id.clone(),
                    entry_id: None,
                })
            } else {
                None
            }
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
    let root = root.as_ref();
    let mut tx = SaveTransaction::begin(root)?;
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
    check_version(expected, &disk_version(&[Some(&raw), Some(&previous_content)]))?;
    // Save, restoration and accepted edits share this transaction. Preserve unresolved
    // anchors so restoring a previous quotation can recover the original binding.
    if !metadata.entity_links.is_empty() {
        crate::services::context::inline_entity_links::resolve_links(
            &mut metadata,
            &read_manifest(root)?.id,
            &previous_content,
            content,
            &read_world_entries(root)?,
        );
    }
    metadata.word_count = word_count(content);
    metadata.scene_count = scene_count(content);
    metadata.updated_at = now.clone();
    metadata.last_saved_at = Some(now);
    let updated =
        format!("{}\n", serde_json::to_string_pretty(&metadata).map_err(|e| e.to_string())?);
    let version = disk_version(&[Some(&updated), Some(content)]);
    tx.stage(&content_path, Some(previous_content.clone()), content.to_owned())?;
    tx.stage(&metadata_path, Some(raw), updated)?;
    let mut revision = None;
    if let Some((source, summary)) = revision_context {
        if previous_content != content || previous_title != metadata.title {
            revision = Some(stage_revision(
                &mut tx,
                root,
                manuscript_target(story_id, document_id, &previous_title),
                source,
                summary,
                &previous_content,
            )?);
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

/// Implements the ensure project layout operation for Project lifecycle.
fn ensure_project_layout(root: impl AsRef<Path>) -> Result<(), String> {
    let root = root.as_ref();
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
        fs::create_dir_all(root.join(dir)).map_err(|error| error.to_string())?;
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

/// Implements the read story documents operation for Project lifecycle.
fn read_story_documents(root: &Path, story_id: &str) -> Result<Vec<ManuscriptDocument>, String> {
    let mut documents = Vec::new();
    let manuscript_root = root.join("stories").join(story_id).join("manuscript");
    if !manuscript_root.exists() {
        return Ok(documents);
    }

    for entry in fs::read_dir(manuscript_root).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        if entry.path().extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        let content = fs::read_to_string(entry.path()).map_err(|error| error.to_string())?;
        let document: ManuscriptDocument =
            serde_json::from_str(&content).map_err(|error| error.to_string())?;
        documents.push(document);
    }

    Ok(documents)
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

/// Implements the word count operation for Project lifecycle.
fn word_count(content: &str) -> usize {
    content
        .split(|character: char| {
            !character.is_alphanumeric() && character != '\'' && character != '’'
        })
        .filter(|token| token.chars().any(char::is_alphanumeric))
        .count()
}

/// Implements the scene count operation for Project lifecycle.
fn scene_count(content: &str) -> usize {
    content
        .lines()
        .filter(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("## ") || trimmed.starts_with("# ")
        })
        .count()
}
