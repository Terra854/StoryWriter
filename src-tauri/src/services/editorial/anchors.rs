//! Only explicit, exact selections can establish new editorial passage links.
//! Metadata updates preserve the old quote even when its chapter later disappears.
use super::*;
use crate::models::{
    manuscript_document::ManuscriptDocument,
    story_memory::{make_anchor, SourceKey},
};
use crate::services::ai_harness::text_edit::slice_by_utf16_range;

const STALE: &str = "The passage or chapter changed. Select it again before attaching.";

/// Derive all persistent fields locally from a saved chapter and the matching open draft.
/// The source text uses raw UTF-16 offsets, including both units of each CRLF pair.
fn attach(
    root: &Path,
    project: &str,
    item: &Item,
    target: Target,
) -> Result<EvidenceAnchor, String> {
    if target.story_id != item.story_id
        || item.document_id.as_ref() != Some(&target.document_id)
        || target.start >= target.end
        || target.end - target.start > 4000
        || target.quote.trim().is_empty()
    {
        return Err(STALE.into());
    }
    let chapter = Chapter::load(root, &item.story_id, &target.document_id)?;
    check_version(Some(&target.disk_version), &chapter.version())?;
    let draft = target.content.as_deref().unwrap_or(&chapter.body);
    let quote = slice_by_utf16_range(draft, target.start, target.end)
        .filter(|s| *s == target.quote)
        .ok_or(STALE)?;
    let byte = quote.as_ptr() as usize - draft.as_ptr() as usize;
    if [byte, byte + quote.len()]
        .into_iter()
        .any(|at| draft[..at].ends_with('\r') && draft[at..].starts_with('\n'))
    {
        return Err(STALE.into());
    }
    let metadata: ManuscriptDocument = serde_json::from_str(&chapter.raw).map_err(|_| STALE)?;
    make_anchor(
        SourceKey {
            project_id: project.into(),
            kind: "manuscript".into(),
            story_id: Some(item.story_id.clone()),
            document_id: target.document_id,
        },
        "body",
        &metadata.title,
        None,
        draft,
        target.start,
        target.end,
    )
    .ok_or_else(|| STALE.into())
}

impl Item {
    /// An edit cannot change the imported record's identity, attribution or evidence.
    /// An explicit attachment may supersede a stale location within this same story.
    fn preserves_origin(&self, old: &Self) -> bool {
        self.kind == old.kind
            && self.story_id == old.story_id
            && self.origin == old.origin
            && self.origin_key == old.origin_key
            && self.reviewer == old.reviewer
            && self.provenance == old.provenance
            && self.source_date == old.source_date
            && self.source_quote == old.source_quote
            && self.dependencies == old.dependencies
            && self.evidence == old.evidence
    }
}

impl Library {
    /// Save one note or task. Imported feedback enters only through a revalidated import.
    pub(super) fn save_item(
        &mut self,
        root: &Path,
        mut item: Item,
        target: Option<Target>,
    ) -> Result<(), String> {
        let slot = if item.id.is_empty() {
            verify_story(root, &self.project_id, &item.story_id)?;
            if item.kind == "feedback" || item.origin == "feedback" {
                return Err("Import feedback through the reviewed source.".into());
            }
            if item.origin == "annotation" {
                // Derive the exact existing quote rather than trusting an arbitrary anchor.
                let note = self
                    .items
                    .iter()
                    .find(|n| {
                        n.kind == "annotation"
                            && n.story_id == item.story_id
                            && n.document_id == item.document_id
                            && Some(&n.id) == item.origin_key.as_ref()
                    })
                    .ok_or(CHANGED)?;
                if item.kind != "task"
                    || target.is_some()
                    || item.anchor.is_some() && item.anchor != note.anchor
                {
                    return Err(STALE.into());
                }
                item.anchor.clone_from(&note.anchor);
            } else if item.anchor.is_some() {
                return Err(STALE.into());
            } else if target.is_none() {
                if let Some(id) = item.document_id.as_deref() {
                    Chapter::load(root, &item.story_id, id)?;
                }
            }
            item.id = Uuid::new_v4().to_string();
            item.created_at = now_rfc3339();
            None
        } else {
            let at = self.items.iter().position(|i| i.id == item.id).ok_or(CHANGED)?;
            let old = &self.items[at];
            if !item.preserves_origin(old)
                || (target.is_none()
                    && (item.anchor != old.anchor || item.document_id != old.document_id))
            {
                return Err(
                    "A task's original evidence and owner cannot be changed by editing its fields."
                        .into(),
                );
            }
            item.created_at.clone_from(&old.created_at);
            Some(at)
        };
        if let Some(selected) = target {
            verify_story(root, &self.project_id, &item.story_id)?;
            item.anchor = Some(attach(root, &self.project_id, &item, selected)?);
        }
        // Reattachment replaces the location, never the original author-selected quote.
        if slot.is_none() && item.source_quote.is_empty() {
            if let Some(anchor) = &item.anchor {
                item.source_quote.clone_from(&anchor.quote);
            }
        }
        item.updated_at = now_rfc3339();
        match slot {
            Some(at) => self.items[at] = item,
            None => self.items.push(item),
        }
        Ok(())
    }
}
