//! Read-only Save All comparison. Only fingerprints go into the receipt, never draft bodies.
use super::{disk_version, read_json, verify_project, Receipt, Target};
use crate::models::manuscript_document::ManuscriptDocument;
use crate::services::{
    document_store::draft_recovery::EditorDraft,
    project_store::atomic_write::SaveTransaction,
    search::retrieval::{read_owned_text, read_source_text},
    world_store::edit_world_entries::tab::review_locked,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The caller verifies both the manifest and the physical project location.
pub(super) struct Scope<'a> {
    pub root: &'a Path,
    pub resolved: &'a Path,
    pub project: &'a str,
    pub drafts: PathBuf,
}

/// Separate content equality from identity, original sidecars and revision attribution.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Fingerprint {
    text: String,
    draft: String,
}

impl Fingerprint {
    /// A malformed digest is a damaged record, never evidence of an outstanding save.
    pub fn valid(&self) -> bool {
        [&self.text, &self.draft]
            .iter()
            .all(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
    }
}

/// The transient comparison payload is not accepted as a persisted receipt.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Snapshot {
    id: String,
    title: String,
    content: String,
    pub(super) disk_version: Option<String>,
    metadata_version: Option<String>,
    facts_version: Option<String>,
    revision_source: Option<String>,
    revision_summary: Option<String>,
}

impl Snapshot {
    /// The save commands trim titles but preserve the exact Markdown, including line endings.
    fn text(&self) -> String {
        disk_version(&[Some(&self.id), Some(self.title.trim()), Some(&self.content)])
    }

    /// Keep the exact title for retry. The aggregate disk guard also binds manuscript links.
    fn fingerprint(&self, target: &Target) -> Fingerprint {
        let text = self.text();
        let draft = disk_version(&[
            Some(&text),
            Some(&self.title),
            Some(&target.session),
            Some(&target.generation.to_string()),
            self.disk_version.as_deref(),
            self.metadata_version.as_deref(),
            self.facts_version.as_deref(),
            self.revision_source.as_deref(),
            self.revision_summary.as_deref(),
        ]);
        Fingerprint { text, draft }
    }
}

/// Missing snapshots are deliberately inconclusive. A text match is not a write acknowledgement.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Comparison {
    pub id: String,
    pub protected: Option<Snapshot>,
    pub disk: Option<Snapshot>,
    pub disk_text_matches: bool,
    pub live_matches: bool,
}

impl Scope<'_> {
    /// Never substitute a newer checkpoint or a sibling session from a copied project.
    fn checkpoint(&self, target: &Target) -> Result<Snapshot, String> {
        let key = disk_version(&[Some(self.project), Some(&target.id)]);
        let bucket = self.drafts.join(key);
        let file = bucket.join(format!("{}.json", disk_version(&[Some(&target.session)])));
        if self.drafts.is_symlink() || bucket.is_symlink() || file.is_symlink() {
            return Err("Redirected draft checkpoint.".into());
        }
        let draft: EditorDraft = read_json(file)?;
        if draft.id != target.id
            || draft.session.as_ref() != Some(&target.session)
            || draft.generation != target.generation
            || draft.origin.as_deref().map(Path::new) != Some(self.root)
            || draft.project_id.as_deref() != Some(self.project)
            || draft.disk_version != target.expected_version
            || draft.title != target.title
        {
            return Err("The protected generation changed. Review the draft again.".into());
        }
        Ok(Snapshot {
            id: draft.id,
            title: draft.title,
            content: draft.content,
            disk_version: draft.disk_version,
            metadata_version: draft.metadata_version,
            facts_version: draft.facts_version,
            revision_source: draft.revision_source,
            revision_summary: draft.revision_summary,
        })
    }

    /// Admission follows checkpointing and precedes every canonical write.
    pub fn protect(&self, batch: &mut Receipt) -> Result<(), String> {
        for target in &mut batch.targets {
            let draft = self.checkpoint(target)?;
            target.submission = Some(draft.fingerprint(target));
        }
        Ok(())
    }

    /// Inspect the guarded files themselves, never a cached tab or a workspace projection.
    fn disk(&self, target: &Target) -> Result<Snapshot, String> {
        let (title, content, version, metadata_version, facts_version) = if let Some(id) =
            &target.entry_id
        {
            let row = review_locked(self.root, self.project, id)?;
            (
                row.entry.name,
                row.notes,
                row.disk_version,
                Some(row.metadata_version),
                Some(row.facts_version),
            )
        } else {
            let story = target.story_id.as_deref().ok_or("Missing story.")?;
            let id = target.document_id.as_deref().ok_or("Missing document.")?;
            let path = format!("stories/{story}/manuscript/{id}.json");
            let raw = read_source_text(self.root, &path)?;
            let doc: ManuscriptDocument = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            if doc.id != id
                || doc.story_id != story
                || Path::new(&doc.metadata_path) != Path::new(&path)
            {
                return Err("Wrong chapter identity.".into());
            }
            let body = read_owned_text(self.root, &doc.content_path, story, id)?;
            let version = disk_version(&[Some(&raw), Some(&body)]);
            (doc.title, body, version, None, None)
        };
        Ok(Snapshot {
            id: target.id.clone(),
            title,
            content,
            disk_version: Some(version),
            metadata_version,
            facts_version,
            revision_source: None,
            revision_summary: None,
        })
    }

    /// A pending journal blocks review instead of replaying edits during a comparison.
    pub fn compare(&self, batch: Receipt, live: Vec<Snapshot>) -> Result<Vec<Comparison>, String> {
        let _lock = SaveTransaction::begin_review(self.root, self.project, self.resolved)?;
        let mut rows = Vec::new();
        for target in batch.targets {
            let matches = |draft: &Snapshot| {
                target.submission.as_ref().is_some_and(|f| draft.fingerprint(&target) == *f)
            };
            let protected = self.checkpoint(&target).ok().filter(matches);
            let live_matches = live.iter().find(|s| s.id == target.id).is_some_and(matches);
            let disk = self.disk(&target).ok();
            let disk_text_matches = disk
                .as_ref()
                .is_some_and(|s| target.submission.as_ref().is_some_and(|f| s.text() == f.text));
            rows.push(Comparison {
                id: target.id,
                protected,
                disk,
                disk_text_matches,
                live_matches,
            });
        }
        verify_project(self.root, self.project, self.resolved)?;
        Ok(rows)
    }
}
