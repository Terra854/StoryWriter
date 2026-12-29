//! Read versioned chapter pairs without opening tabs or changing the author's workspace.
use crate::models::manuscript_document::ManuscriptDocument;
use crate::services::project_store::{
    atomic_write::{disk_version, read_consistent_bound},
    path_safety::join_project_path,
    project_lifecycle::{manuscript_metadata_path, read_workspace},
};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

/// The two original files are also the reversible before-image of a structural change.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chapter {
    /// Local document ID within the reviewed story.
    pub id: String,
    /// Exact chapter metadata including unknown top-level extensions.
    pub raw: String,
    /// Raw source including its original newline conventions.
    pub body: String,
}

impl Chapter {
    /// Reject identity and path mismatches even when both files exist.
    pub fn load(root: &Path, story: &str, id: &str) -> Result<Self, String> {
        let path = manuscript_metadata_path(root, story, id)?;
        if path.is_symlink() || path.with_extension("md").is_symlink() {
            return Err("Unsafe chapter path.".into());
        }
        let raw = fs::read_to_string(&path).map_err(|_| "Unavailable chapter metadata.")?;
        let meta: ManuscriptDocument =
            serde_json::from_str(&raw).map_err(|_| "Invalid chapter metadata.")?;
        if meta.story_id != story
            || meta.id != id
            || join_project_path(root, &meta.metadata_path)? != path
            || join_project_path(root, &meta.content_path)? != path.with_extension("md")
        {
            return Err("Chapter owner changed. Refresh the outline.".into());
        }
        let body = fs::read_to_string(path.with_extension("md")).map_err(|_| {
            "Unavailable manuscript. Restore the missing file or check its permissions."
        })?;
        Ok(Self { id: id.into(), raw, body })
    }

    /// Share the normal save guard so an edit in another window invalidates a move.
    pub fn version(&self) -> String {
        disk_version(&[Some(&self.raw), Some(&self.body)])
    }
}

/// Check the project and story independently of renderer-provided chapter identifiers.
pub(crate) fn verify_story(root: &Path, project: &str, story: &str) -> Result<(), String> {
    use crate::services::project_store::manifest_repository::read_manifest;
    manuscript_metadata_path(root, story, "owner")?;
    let dir = root.join("stories").join(story);
    let path = dir.join("story.json");
    if root.join("stories").is_symlink()
        || dir.is_symlink()
        || path.is_symlink()
        || dir.join("manuscript").is_symlink()
    {
        return Err("Unsafe story path.".into());
    }
    let owner: crate::models::story::Story =
        serde_json::from_slice(&fs::read(path).map_err(|_| "Unavailable story.")?)
            .map_err(|_| "Invalid story.")?;
    if read_manifest(root)?.id != project || owner.id != story || owner.project_id != project {
        return Err("The project or story changed. Reopen the outline.".into());
    }
    Ok(())
}

/// Read a small ordered group. Enumerate filenames once for fresh membership without
/// parsing the rest of the project or touching history on the first navigation.
pub fn read_batch(
    root: &Path,
    project: &str,
    story: &str,
    ids: &[String],
    catalog: bool,
) -> Result<serde_json::Value, String> {
    let resolved = fs::canonicalize(root).map_err(|e| e.to_string())?;
    read_consistent_bound(root, project, &resolved, || {
        read_batch_locked(root, project, story, ids, catalog)
    })
}

/// Use an existing read guard for the exact folder supplied by the desktop.
pub(crate) fn read_batch_locked(
    root: &Path,
    project: &str,
    story: &str,
    ids: &[String],
    catalog: bool,
) -> Result<serde_json::Value, String> {
    use serde_json::json;
    verify_story(root, project, story)?;
    if ids.len() > 24 || ids.iter().collect::<std::collections::HashSet<_>>().len() != ids.len() {
        return Err("Invalid outline batch.".into());
    }
    let mut result = json!({});
    if catalog {
        let mut owners = Vec::new();
        let dir = root.join("stories").join(story).join("manuscript");
        if dir.exists() {
            for file in fs::read_dir(dir).map_err(|_| "Could not enumerate chapters.")? {
                let name = file.map_err(|_| "Could not identify chapter.")?.file_name();
                if let Some(id) = name.to_str().and_then(|s| s.strip_suffix(".json")) {
                    owners.push(id.to_owned());
                }
            }
        }
        owners.sort();
        result["owners"] = json!(owners);
    }
    let mut rows = Vec::new();
    for id in ids {
        let path = manuscript_metadata_path(root, story, id)?;
        let mut row = json!({"id":id,"title":id,"records":[]});
        let chapter = if path.is_symlink() || path.with_extension("md").is_symlink() {
            Err("Unsafe chapter path.".into())
        } else {
            Chapter::load(root, story, id)
        };
        match chapter {
            Ok(c) => {
                let raw = super::scene_records::metadata(&c)?;
                row["title"] = raw["title"].clone();
                row["order"] = raw["display_order"].clone();
                row["version"] = c.version().into();
                match super::scene_records::Collection::read(&raw, &c.body) {
                    Ok(data) => row["records"] = json!(data.records),
                    Err(error) => row["warning"] = error.into(),
                }
                row["body"] = c.body.into();
            }
            Err(error) => row["error"] = error.into(),
        }
        rows.push(row);
    }
    result["chapters"] = rows.into();
    Ok(result)
}

/// One unavailable chapter must not prevent navigation through healthy passages.
pub fn read_story(root: &Path, project: &str, story: &str) -> Result<serde_json::Value, String> {
    let resolved = fs::canonicalize(root).map_err(|e| e.to_string())?;
    read_consistent_bound(root, project, &resolved, || read_story_locked(root, project, story))
}

/// Read a complete story inside a caller's shared lock, including its history.
pub(crate) fn read_story_locked(
    root: &Path,
    project: &str,
    story: &str,
) -> Result<serde_json::Value, String> {
    verify_story(root, project, story)?;
    let workspace = read_workspace(root)?;
    if workspace.project_id != project
        || !workspace.stories.iter().any(|s| s.id == story && s.project_id == project)
    {
        return Err("The project or story changed. Reopen the outline.".into());
    }
    let mut chapters = Vec::new();
    for document in workspace.documents.iter().filter(|doc| doc.story_id == story) {
        let mut row = serde_json::json!({"id":document.id,"title":document.title,"records":[]});
        match Chapter::load(root, story, &document.id) {
            Ok(chapter) => {
                row["version"] = chapter.version().into();
                match super::scene_records::Collection::read(
                    &super::scene_records::metadata(&chapter)?,
                    &chapter.body,
                ) {
                    Ok(data) => {
                        row["records"] =
                            serde_json::to_value(data.records).map_err(|e| e.to_string())?
                    }
                    Err(error) => row["warning"] = error.into(),
                }
                row["body"] = chapter.body.into();
            }
            Err(error) => row["error"] = error.into(),
        }
        chapters.push(row);
    }
    let (history, warning) = match super::scene_history::history(root, project, story) {
        Ok(list) => (list, None),
        Err(e) => (vec![], Some(e)),
    };
    Ok(serde_json::json!({"chapters":chapters,"history":history,"warning":warning}))
}

/// Bind approval to the relevant metadata without indexing private planning text. Only
/// the digest is carried into review and only referenced event dates affect that digest.
pub(crate) fn structure_context(
    root: &Path,
    doc: &ManuscriptDocument,
    workspace: &crate::models::project_workspace::ProjectWorkspace,
) -> Result<String, String> {
    let raw = fs::read_to_string(manuscript_metadata_path(root, &doc.story_id, &doc.id)?)
        .map_err(|_| "Missing chapter metadata.")?;
    structure_context_from_raw(&raw, doc, workspace)
}

/// Use the exact metadata paired with a reviewed chapter rather than reopening its file.
pub(crate) fn structure_context_from_raw(
    raw: &str,
    doc: &ManuscriptDocument,
    workspace: &crate::models::project_workspace::ProjectWorkspace,
) -> Result<String, String> {
    let data: serde_json::Value =
        serde_json::from_str(raw).map_err(|_| "Invalid chapter metadata.")?;
    if data["story_id"] != doc.story_id || data["id"] != doc.id {
        return Err("Invalid chapter owner.".into());
    }
    let structure = &data["scene_structure"];
    let mut dates = Vec::new();
    for record in structure["records"].as_array().into_iter().flatten() {
        if let Some(id) = record["plan"]["event"].as_str() {
            for event in workspace.timeline_events.iter().filter(|e| e.id == id) {
                dates.push((
                    &event.id,
                    &event.project_id,
                    event.year,
                    event.time_order,
                    &event.date_mode,
                    &event.relative_to_event_id,
                ));
            }
        }
    }
    Ok(disk_version(&[Some(
        &serde_json::json!([doc.story_id, doc.id, doc.display_order, structure, dates]).to_string(),
    )]))
}

/// Select only the current chapter's time and viewpoint. Never return private planning
/// notes to the model preview or trust a mismatched editor baseline.
pub fn scene_defaults(
    root: &Path,
    project: &str,
    story: &str,
    id: &str,
    version: &str,
) -> Result<serde_json::Value, String> {
    let resolved = fs::canonicalize(root).map_err(|e| e.to_string())?;
    read_consistent_bound(root, project, &resolved, || {
        scene_defaults_locked(root, project, story, id, version)
    })
}

/// Only a chapter matching the editor's paired metadata and body can supply defaults.
pub(crate) fn scene_defaults_locked(
    root: &Path,
    project: &str,
    story: &str,
    id: &str,
    version: &str,
) -> Result<serde_json::Value, String> {
    verify_story(root, project, story)?;
    let c = Chapter::load(root, story, id)?;
    if c.version() != version {
        return Err("The scene changed on disk. Reload before using scene dates.".into());
    }
    verified_scene_plans(&c)
}

/// A caller already holding a consistent snapshot may safely project dates without relocking.
pub(crate) fn verified_scene_plans(c: &Chapter) -> Result<serde_json::Value, String> {
    let records =
        super::scene_records::Collection::read(&super::scene_records::metadata(c)?, &c.body)?
            .records;
    let values = records
        .iter()
        .filter(|r| r.index.is_some())
        .map(|r| {
            serde_json::json!({
                "index": r.index, "year": r.plan["year"], "time_order": r.plan["time_order"],
                "event": r.plan["event"], "offset": r.plan["offset"], "pov": r.plan["pov"],
            })
        })
        .collect::<Vec<_>>();
    Ok(serde_json::json!(values))
}
