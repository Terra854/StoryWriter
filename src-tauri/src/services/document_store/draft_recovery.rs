//! Recover private editor drafts by immutable project identity, qualified tab and editing session.
use crate::services::project_store::{
    atomic_write::{disk_version, read_optional, write_atomic},
    manifest_repository::read_manifest,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// A saved baseline is distinct from an in-memory generation. Optional fields allow legacy review.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditorDraft {
    pub id: String,
    pub title: String,
    pub content: String,
    /// A verified ancestor allows conflict review after restart. Older drafts have none.
    pub saved_title: Option<String>,
    pub saved_content: Option<String>,
    /// Private-file optimization only. The editor always receives the full ancestor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    saved_patch: Option<AncestorPatch>,
    pub baseline_version: Option<String>,
    pub metadata_version: Option<String>,
    pub facts_version: Option<String>,
    /// Only returned for reads. A damaged sibling must never hide an intact session.
    #[serde(default, skip_deserializing, skip_serializing_if = "Option::is_none")]
    pub recovery_warning: Option<String>,
    pub disk_version: Option<String>,
    pub revision_source: Option<String>,
    pub revision_summary: Option<String>,
    pub project_id: Option<String>,
    pub session: Option<String>,
    pub origin: Option<String>,
    pub recorded_at: Option<String>,
    #[serde(default)]
    pub generation: u64,
    /// A read token binds explicit cleanup to the exact bytes displayed for review.
    pub token: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<EditorDraft>,
}

/// A single self-contained splice relative to this record's full, readable draft.
/// No earlier checkpoint or project file is needed after a move or crash.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AncestorPatch {
    prefix: usize,
    suffix: usize,
    middle: String,
    version: String,
}

impl EditorDraft {
    /// Compare whole blocks first so a routine keystroke near the end does not
    /// require a per-character scan of the entire chapter in debug builds.
    fn compact(&mut self) {
        let Some(saved) = self.saved_content.as_deref().filter(|s| s.len() >= 65536) else {
            return;
        };
        let n = saved.len().min(self.content.len());
        let mut prefix = 0;
        let mut suffix = 0;
        let a = saved.as_bytes();
        let b = self.content.as_bytes();
        while prefix + 4096 <= n && a[prefix..prefix + 4096] == b[prefix..prefix + 4096] {
            prefix += 4096;
        }
        while prefix + suffix + 4096 <= n
            && a[a.len() - suffix - 4096..a.len() - suffix]
                == b[b.len() - suffix - 4096..b.len() - suffix]
        {
            suffix += 4096;
        }
        while !saved.is_char_boundary(prefix) {
            prefix -= 1;
        }
        while !saved.is_char_boundary(saved.len() - suffix) {
            suffix -= 1;
        }
        if prefix + suffix < saved.len() / 2 {
            return;
        }
        self.saved_patch = Some(AncestorPatch {
            prefix,
            suffix,
            middle: saved[prefix..saved.len() - suffix].to_owned(),
            version: disk_version(&[Some(saved)]),
        });
        self.saved_content = None;
    }

    /// Reject invalid offsets or a mismatched ancestor before merge or replacement.
    fn decode(raw: &str) -> Result<Self, String> {
        let mut draft: Self =
            serde_json::from_str(raw).map_err(|_| "Damaged editor recovery data.")?;
        if let Some(patch) = draft.saved_patch.take() {
            let invalid = "Damaged recovery ancestor.";
            let end = draft.content.len().checked_sub(patch.suffix).ok_or(invalid)?;
            if draft.saved_content.is_some() || patch.prefix > end {
                return Err(invalid.into());
            }
            let saved = [
                draft.content.get(..patch.prefix).ok_or(invalid)?,
                &patch.middle,
                draft.content.get(end..).ok_or(invalid)?,
            ]
            .concat();
            if disk_version(&[Some(&saved)]) != patch.version {
                return Err(invalid.into());
            }
            draft.saved_content = Some(saved);
        }
        Ok(draft)
    }
}

/// Prefer per-user storage, avoiding shared temporary directories for unpublished work.
pub(crate) fn directory() -> Result<PathBuf, String> {
    ["STORYWRITER_APP_DATA_DIR", "LOCALAPPDATA", "HOME", "USERPROFILE"]
        .into_iter()
        .find_map(|key| std::env::var_os(key).filter(|s| !s.is_empty()))
        .map(|root| PathBuf::from(root).join(".storywriter/editor-recovery"))
        .ok_or_else(|| "No private storage available for editor recovery.".into())
}

/// Draft writes remain available during a project disk failure. Use the UUID from the opened project.
pub fn recover(
    project_path: &str,
    action: &str,
    draft: EditorDraft,
) -> Result<Option<EditorDraft>, String> {
    let id = draft
        .project_id
        .clone()
        .filter(|id| !id.trim().is_empty())
        .ok_or("Missing recovery project identity.")?;
    if action == "read" && read_manifest(project_path)?.id != id {
        return Err("The project at this location changed. Reopen it to review drafts.".into());
    }
    recover_in(&directory()?, &id, project_path, action, draft)
}

/// Keep independent editing sessions separate, including clones and deferred older drafts.
fn recover_in(
    directory: &Path,
    project_id: &str,
    project_path: &str,
    action: &str,
    mut draft: EditorDraft,
) -> Result<Option<EditorDraft>, String> {
    if draft.id.trim().is_empty() || project_path.trim().is_empty() {
        return Err("Missing editor recovery identity.".into());
    }
    let key = disk_version(&[Some(project_id), Some(&draft.id)]);
    let bucket = directory.join(&key);
    fs::create_dir_all(&bucket).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700))
            .map_err(|e| e.to_string())?;
    }
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(bucket.join(".lock"))
        .map_err(|e| e.to_string())?;
    lock.lock().map_err(|e| e.to_string())?;
    let legacy =
        directory.join(format!("{}.json", disk_version(&[Some(project_path), Some(&draft.id)])));
    let session_path =
        |session: &str| bucket.join(format!("{}.json", disk_version(&[Some(session)])));
    if action == "read" {
        let mut paths = vec![legacy.clone()];
        let mut damaged = false;
        for item in fs::read_dir(&bucket).map_err(|e| e.to_string())? {
            let Ok(item) = item else {
                damaged = true;
                continue;
            };
            if item.path().extension().is_some_and(|e| e == "json") {
                if item.file_type().is_ok_and(|kind| kind.is_file()) {
                    paths.push(item.path());
                } else {
                    damaged = true;
                }
            }
        }
        let mut records = Vec::new();
        for path in paths {
            if path.is_symlink() {
                damaged = true;
                continue;
            }
            let raw = match read_optional(&path) {
                Ok(Some(raw)) => raw,
                Ok(None) => continue,
                Err(_) => {
                    damaged = true;
                    continue;
                }
            };
            let Ok(mut record) = EditorDraft::decode(&raw) else {
                damaged = true;
                continue;
            };
            if record.id != draft.id
                || (path != legacy
                    && (record.project_id.as_deref() != Some(project_id)
                        || record.session.as_deref().map(session_path).as_ref() != Some(&path)))
            {
                damaged = true;
                continue;
            }
            if path == legacy {
                record.session = None;
                record.origin = None;
            }
            record.token = Some(disk_version(&[Some(&raw)]));
            record.others.clear();
            records.push(record);
        }
        records.sort_by(|a, b| a.recorded_at.cmp(&b.recorded_at));
        const WARNING: &str = "Some private drafts could not be read or verified. The original recovery files have been preserved.";
        if damaged && records.is_empty() {
            return Err(WARNING.into());
        }
        return Ok(records.pop().map(|mut newest| {
            newest.recovery_warning = damaged.then(|| WARNING.into());
            newest.others = records;
            newest
        }));
    }
    let path = match draft.session.as_deref() {
        Some(session) if !session.is_empty() => session_path(session),
        None if action == "clear" && draft.token.is_some() => legacy,
        _ => return Err("Missing editor recovery session.".into()),
    };
    if path.is_symlink() {
        return Err("Invalid editor recovery record.".into());
    }
    if let Some(raw) = read_optional(&path)? {
        let saved = EditorDraft::decode(&raw)?;
        if saved.id != draft.id
            || draft.token.as_ref().is_some_and(|t| *t != disk_version(&[Some(&raw)]))
            || saved.generation > draft.generation
            || saved.session != draft.session
            || (draft.session.is_some()
                && (saved.project_id.as_deref() != Some(project_id)
                    || (draft.token.is_none() && saved.origin.as_deref() != Some(project_path))))
        {
            return Err("A newer or different draft exists. Review it again.".into());
        }
    } else if action == "clear" {
        return Ok(None);
    }
    match action {
        "write" => {
            if draft.saved_patch.is_some() {
                return Err("Expected a complete recovery draft.".into());
            }
            draft.origin = Some(project_path.to_string());
            draft.project_id = Some(project_id.to_string());
            draft.recorded_at =
                Some(crate::services::project_store::project_lifecycle::now_rfc3339());
            draft.others.clear();
            draft.token = None;
            draft.compact();
            write_atomic(path, &serde_json::to_vec(&draft).map_err(|e| e.to_string())?)?;
        }
        "clear" => fs::remove_file(path).map_err(|e| e.to_string())?,
        _ => return Err("Unknown editor recovery operation.".into()),
    }
    Ok(None)
}
#[cfg(test)]
mod tests {
    use super::*;

    /// The same initial chapter slug occurs in every new project.
    fn sample(generation: u64) -> EditorDraft {
        serde_json::from_value(serde_json::json!({
            "id":"story-main:chapter-1","title":"Chapter","content":"",
            "diskVersion":"original","generation":generation,"session":"window-a"
        }))
        .unwrap()
    }

    /// Edits in the middle may cross both UTF-8 block boundaries and CRLF lines.
    #[test]
    fn compact_copies_restore_without_the_project_and_reject_damaged_splices() {
        let mut draft = sample(1);
        let left = "文".repeat(30000);
        let right = "📚\r\n".repeat(18000);
        let saved = format!("{left}original{right}");
        draft.content = format!("{left}replacement{right}");
        draft.saved_content = Some(saved.clone());
        let full = serde_json::to_string(&draft).unwrap();
        assert_eq!(EditorDraft::decode(&full).unwrap().saved_content.as_ref(), Some(&saved));
        draft.compact();
        let compact = serde_json::to_string(&draft).unwrap();
        assert!(compact.len() < full.len() * 6 / 10);
        let restored = EditorDraft::decode(&compact).unwrap();
        assert_eq!(restored.content, draft.content);
        assert_eq!(restored.saved_content, Some(saved));
        draft.saved_patch.as_mut().unwrap().middle.push('x');
        assert!(EditorDraft::decode(&serde_json::to_string(&draft).unwrap()).is_err());
        draft.saved_patch.as_mut().unwrap().suffix = usize::MAX;
        assert!(EditorDraft::decode(&serde_json::to_string(&draft).unwrap()).is_err());
    }

    /// A moved project may review its draft, but a reused folder cannot retrieve it.
    #[test]
    fn origin_and_version_protect_recovery() {
        let temp = tempfile::tempdir().unwrap();
        let run = |uuid: &str, path: &str, action: &str, draft| {
            recover_in(temp.path(), uuid, path, action, draft)
        };
        run("one", "original", "write", sample(2)).unwrap();
        assert!(run("two", "original", "read", sample(0)).unwrap().is_none());
        let record = run("one", "moved", "read", sample(0)).unwrap().unwrap();
        assert_eq!(record.origin.as_deref(), Some("original"));
        assert_eq!(record.content, "");
        assert!(run("one", "original", "write", sample(1)).is_err());
        run("one", "original", "write", sample(3)).unwrap();
        assert!(run("one", "original", "clear", record).is_err());
        assert_eq!(run("one", "original", "read", sample(0)).unwrap().unwrap().generation, 3);
        run("one", "original", "clear", sample(3)).unwrap();
        assert!(run("one", "original", "read", sample(0)).unwrap().is_none());
    }

    /// Legacy records and deferred drafts must survive an unrelated new session.
    #[test]
    fn deferred_records_remain_separate() {
        let temp = tempfile::tempdir().unwrap();
        let key = disk_version(&[Some("here"), Some(&sample(0).id)]);
        let legacy = temp.path().join(format!("{key}.json"));
        fs::write(&legacy, r#"{"id":"story-main:chapter-1","title":"Old","content":"prior"}"#)
            .unwrap();
        let run = |action: &str, draft| recover_in(temp.path(), "one", "here", action, draft);
        let old = run("read", sample(0)).unwrap().unwrap();
        assert!(old.origin.is_none());
        run("write", sample(1)).unwrap();
        let mut second = sample(1);
        second.session = Some("window-b".into());
        run("write", second).unwrap();
        let records = run("read", sample(0)).unwrap().unwrap();
        assert_eq!(records.others.len(), 2);
        run("clear", old).unwrap();
        assert!(!legacy.exists());
        assert_eq!(run("read", sample(0)).unwrap().unwrap().others.len(), 1);
    }

    /// A corrupt sibling must not hide the healthy ancestor or be cleared along with it.
    #[test]
    fn damaged_sessions_are_preserved_and_reported_alongside_healthy_drafts() {
        let temp = tempfile::tempdir().unwrap();
        let run = |action: &str, draft| recover_in(temp.path(), "one", "here", action, draft);
        let mut original = sample(1);
        original.saved_content = Some("ancestor".into());
        original.baseline_version = Some("baseline".into());
        original.metadata_version = Some("metadata".into());
        original.facts_version = Some("facts".into());
        let bucket = temp.path().join(disk_version(&[Some("one"), Some(&original.id)]));
        run("write", original).unwrap();
        let damaged = bucket.join("unreadable.json");
        fs::write(&damaged, "{").unwrap();
        let healthy = run("read", sample(0)).unwrap().unwrap();
        assert!(healthy.recovery_warning.is_some());
        assert_eq!(healthy.saved_content.as_deref(), Some("ancestor"));
        assert_eq!(healthy.baseline_version.as_deref(), Some("baseline"));
        assert_eq!(healthy.metadata_version.as_deref(), Some("metadata"));
        assert_eq!(healthy.facts_version.as_deref(), Some("facts"));
        assert!(healthy.token.is_some());
        run("clear", healthy).unwrap();
        assert!(run("read", sample(0)).unwrap_err().contains("preserved"));
        assert_eq!(fs::read_to_string(damaged).unwrap(), "{");
    }
}
