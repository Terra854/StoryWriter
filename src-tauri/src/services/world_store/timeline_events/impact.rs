//! Inspect persisted references without resolving detached scenes or rewriting title anchors.
use super::{ProjectWorkspace, TimelineEvent, TimelineRemovalImpact};
use crate::models::story_memory::source_version;
use crate::services::document_store::{
    scene_records::Collection,
    scenes::{verify_story, Chapter},
};
use serde_json::{json, Value};
use std::path::Path;

/// An old title-based anchor or event ID may itself contain colons. Only the final part
/// is an offset. Match the same syntax as storyAnchorYear, preserving signs and order zero.
fn anchor<'a>(value: Option<&'a str>, prefix: &str) -> Option<&'a str> {
    let (key, offset) = value?.strip_prefix(prefix)?.rsplit_once(':')?;
    let digits = offset.strip_prefix('-').unwrap_or(offset);
    (!key.is_empty() && !digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit()))
        .then_some(key)
}

/// Prevent a title-only reference from silently changing owners when the number of matches
/// changes, including orphaned titles and previously ambiguous pairs.
pub(super) fn guard_title(workspace: &ProjectWorkspace, title: &str) -> Result<(), String> {
    if let Some(story) = workspace
        .stories
        .iter()
        .find(|s| anchor(s.timeline_anchor.as_deref(), "relative:") == Some(title))
    {
        return Err(format!(
            "Repair the title-based timeline anchor in “{}” before changing events named “{title}”.",
            story.name
        ));
    }
    Ok(())
}

/// Hash qualified identities and the fields behind the preview, not just the number of
/// matching labels. Moving a reference between two chapters with the same title matters.
pub(super) fn inspect(
    root: &Path,
    workspace: &ProjectWorkspace,
    event: &TimelineEvent,
) -> Result<TimelineRemovalImpact, String> {
    let mut references = Vec::new();
    let mut blockers = Vec::new();
    let mut evidence = vec![json!(event)];
    for other in &workspace.timeline_events {
        if other.relative_to_event_id.as_deref().map(str::trim) == Some(&event.id) {
            blockers.push(format!(
                "Reassign the dependent event “{}” first. Its parent would be missing.",
                other.title
            ));
            evidence.push(json!(other));
        }
    }
    for story in &workspace.stories {
        verify_story(root, &workspace.project_id, &story.id)?;
        let title_link =
            anchor(story.timeline_anchor.as_deref(), "relative:") == Some(&event.title);
        if title_link || anchor(story.timeline_anchor.as_deref(), "event:") == Some(&event.id) {
            evidence.push(json!([story.id, story.name, story.timeline_anchor]));
            if title_link {
                blockers.push(format!(
                    "Repair the title-based timeline anchor in “{}” first.",
                    story.name
                ));
            } else {
                references.push(format!("Story anchor · {}", story.name));
            }
        }
    }
    for doc in &workspace.documents {
        let story = workspace
            .stories
            .iter()
            .find(|story| story.id == doc.story_id)
            .ok_or("A chapter owner is missing. Repair the story first.")?;
        let chapter = Chapter::load(root, &story.id, &doc.id)?;
        let raw: Value =
            serde_json::from_str(&chapter.raw).map_err(|_| "Unreadable chapter metadata.")?;
        if raw.get("scene_structure").is_none() {
            continue;
        }
        // Include planned and detached records, even if the manuscript has since changed.
        for row in Collection::read(&raw, &chapter.body)?.records {
            if row.plan["event"].as_str() != Some(&event.id) {
                continue;
            }
            let title = row.plan["title"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Untitled scene");
            references.push(format!("Scene · {} / {} / {title}", story.name, doc.title));
            evidence.push(json!([
                story.id, story.name, doc.id, doc.title, row.id, row.index, row.plan
            ]));
        }
    }
    let impact_version = source_version(&Value::Array(evidence).to_string());
    Ok(TimelineRemovalImpact { references, blockers, impact_version })
}
