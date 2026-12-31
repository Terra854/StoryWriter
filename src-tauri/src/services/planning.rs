//! Private author plans live in one optional, project-bound document. Neither reads
//! nor saves project these records into manuscript, canon, search or provider context.
use super::project_store::atomic_write::{
    check_version, disk_version, read_consistent_bound, SaveTransaction,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

mod sources;
#[cfg(test)]
mod tests;
mod validation;

const FILE: &str = "planning.json";
const MAX_BYTES: u64 = 16 * 1024 * 1024;
const INVALID: &str =
    "Cannot safely open planning.json. Preserve the file and check its format, project and permissions.";

/// Both identifiers must match the originally opened project before recovery or replacement.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    project_path: PathBuf,
    resolved_root: PathBuf,
    project_id: String,
}

/// A single file version guards all linked records, including removals and reordering.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Update {
    owner: Owner,
    version: String,
    data: PlanData,
}

/// Only the native layer supplies the file schema and owning project.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    schema: u32,
    project_id: String,
    data: PlanData,
}

/// A missing sidecar has an empty projection and a distinct absent-file version.
#[derive(Debug, Serialize)]
pub struct Snapshot {
    version: String,
    data: PlanData,
}

/// Keep the three authored collections complete. Missing fields must never clear data.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PlanData {
    overviews: Vec<Overview>,
    tracks: Vec<Track>,
    series: Vec<Series>,
}

/// The working premise remains authoritative in story metadata.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Overview {
    story_id: String,
    themes: String,
    conflict: String,
    stakes: String,
    ending: String,
    alternatives: String,
}

/// The primary story owns a track, with additional books explicitly named for shared work.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Track {
    id: String,
    story_id: String,
    story_ids: Vec<String>,
    kind: String,
    title: String,
    intent: String,
    state: String,
    character_id: Option<String>,
    parent_id: Option<String>,
    beats: Vec<Beat>,
}

/// Prerequisites are directional. Thematic associations may point in either direction.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Beat {
    id: String,
    title: String,
    role: String,
    notes: String,
    state: String,
    scenes: Vec<SceneLink>,
    requires: Vec<String>,
    related: Vec<String>,
}

/// The last known chapter and label help with repair but never substitute for a stable ID.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
struct SceneLink {
    story_id: String,
    chapter_id: String,
    scene_id: String,
    label: String,
}

/// Array order is author-selected reading order, independent of world chronology.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Series {
    id: String,
    title: String,
    story_ids: Vec<String>,
    disclosures: Vec<Disclosure>,
}

/// Only separately authored text is released. A qualified fact is a reference, never its text.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Disclosure {
    id: String,
    at: SceneLink,
    text: String,
    entry_id: Option<String>,
    fact_id: Option<String>,
}

/// Read only a regular file directly inside the verified root. The bounded read also
/// covers an external writer growing the file between the metadata and content reads.
fn read(root: &Path, project: &str) -> Result<(PlanData, Option<String>), String> {
    let path = root.join(FILE);
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok((PlanData::default(), None));
        }
        Ok(metadata) if metadata.is_file() && metadata.len() <= MAX_BYTES => {}
        _ => return Err(INVALID.into()),
    }
    let mut raw = String::new();
    fs::File::open(path)
        .map_err(|_| INVALID)?
        .take(MAX_BYTES + 1)
        .read_to_string(&mut raw)
        .map_err(|_| INVALID)?;
    if raw.len() as u64 > MAX_BYTES {
        return Err(INVALID.into());
    }
    let document: Document = serde_json::from_str(&raw).map_err(|_| INVALID)?;
    if document.schema != 1 || document.project_id != project {
        return Err(INVALID.into());
    }
    document.data.validate()?;
    Ok((document.data, Some(raw)))
}

/// Resolve a pending save before reading. A clean read requires no write access.
pub fn load(owner: Owner) -> Result<Snapshot, String> {
    read_consistent_bound(&owner.project_path, &owner.project_id, &owner.resolved_root, || {
        let (data, raw) = read(&owner.project_path, &owner.project_id)?;
        Ok(Snapshot { version: disk_version(&[raw.as_deref()]), data })
    })
}

/// Recheck the exact approved release against current saved sources under one lock.
/// A private caption, note or other matching substring is never a disclosure.
pub(crate) fn verify_disclosure(owner: Owner, version: &str, text: &str) -> Result<String, String> {
    let root = &owner.project_path;
    read_consistent_bound(root, &owner.project_id, &owner.resolved_root, || {
        let (data, raw) = read(root, &owner.project_id)?;
        check_version(Some(version), &disk_version(&[raw.as_deref()]))?;
        let mut matching = data
            .series
            .iter()
            .flat_map(|s| s.disclosures.iter().map(move |d| (s, d)))
            .filter(|(_, d)| d.text == text);
        let (series, disclosure) =
            matching.next().ok_or("Refresh the reader view and review the disclosure again.")?;
        if matching.next().is_some() {
            return Err("More than one disclosure has this text. Make the release unique before asking for advice.".into());
        }
        sources::reader_binding(root, &owner.project_id, series, disclosure)
    })
}

/// A reviewed save must not replay unrelated work or normalize a damaged existing file.
/// Recheck new source assignments inside the lock, leaving stale evidence repairable.
pub fn save(request: Update) -> Result<Snapshot, String> {
    let Update { owner, version, data } = request;
    let root = &owner.project_path;
    let mut tx = SaveTransaction::begin_review(root, &owner.project_id, &owner.resolved_root)?;
    let (old, before) = read(root, &owner.project_id)?;
    check_version(Some(&version), &disk_version(&[before.as_deref()]))?;
    // A read-only destination can otherwise leave a prepared journal that cannot publish.
    if before.is_some()
        && fs::metadata(root.join(FILE)).map_err(|_| INVALID)?.permissions().readonly()
    {
        return Err("Planning is read-only. Check the file permissions before saving.".into());
    }
    data.validate()?;
    let document = Document { schema: 1, project_id: owner.project_id, data };
    let mut after = serde_json::to_string_pretty(&document).map_err(|_| INVALID)?;
    after.push('\n');
    if after.len() as u64 > MAX_BYTES {
        return Err("The plan exceeds the 16 MiB project limit. Reduce it before saving.".into());
    }
    document.data.verify_changes(root, &document.project_id, &old)?;
    let version = disk_version(&[Some(&after)]);
    tx.stage(&root.join(FILE), before, after)?;
    tx.commit()?;
    Ok(Snapshot { version, data: document.data })
}
