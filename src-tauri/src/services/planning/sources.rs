//! Recheck newly assigned sources under the caller's project lock. Unchanged links
//! survive removals so the author can inspect and repair them individually.
use super::*;
use crate::{
    models::world_entry::WorldEntry,
    services::{
        document_store::scenes::verify_story,
        search::retrieval::read_source_text,
        storyboard::check_scene_links,
        world_store::fact_policy::{classify_project_facts, read_world_facts},
    },
};
use std::collections::{HashMap, HashSet};

const ENTRY: &str = "The linked world entry is missing or belongs to a different project.";
const FACT: &str = "Choose a unique, eligible fact from the linked world entry.";

type SceneGroups<'a> = HashMap<(&'a str, bool), Vec<(&'a str, &'a str)>>;

/// Group work by source, so a shared scene or entry is checked once per assignment kind.
#[derive(Default)]
pub(super) struct Sources<'a> {
    stories: HashSet<&'a str>,
    scenes: SceneGroups<'a>,
    entries: HashMap<&'a str, HashSet<&'a str>>,
}

impl<'a> Sources<'a> {
    /// Planned scenes may anchor a private beat but cannot release anything to a reader.
    fn scene(&mut self, link: &'a SceneLink, allow_planned: bool) {
        self.scenes
            .entry((&link.story_id, allow_planned))
            .or_default()
            .push((&link.chapter_id, &link.scene_id));
    }

    /// Changing a disclosure's text is itself a new release decision.
    pub(super) fn disclosure(&mut self, disclosure: &'a Disclosure) {
        self.scene(&disclosure.at, false);
        if let (Some(entry), Some(fact)) = (&disclosure.entry_id, &disclosure.fact_id) {
            self.entries.entry(entry).or_default().insert(fact);
        }
    }

    /// These reads must not reacquire the project lock held by the save or advice check.
    pub(super) fn check(self, root: &Path, project: &str) -> Result<(), String> {
        for story in self.stories {
            verify_story(root, project, story)?;
        }
        for ((story, allow_planned), links) in self.scenes {
            check_scene_links(root, project, story, allow_planned, &links)?;
        }
        for (id, requested) in self.entries {
            check_entry(root, project, id, &requested)?;
        }
        Ok(())
    }
}

/// Validate each qualified source without projecting its private text into the planning API.
fn check_entry(
    root: &Path,
    project: &str,
    id: &str,
    requested: &HashSet<&str>,
) -> Result<(), String> {
    let raw = read_source_text(root, &format!("world/entries/{id}.json")).map_err(|_| ENTRY)?;
    let entry: WorldEntry = serde_json::from_str(&raw).map_err(|_| ENTRY)?;
    let notes = format!("world/entries/{id}.md");
    let expected = root.canonicalize().map_err(|_| ENTRY)?.join(&notes);
    if entry.project_id != project
        || entry.id != id
        || Path::new(&entry.notes_path) != Path::new(&notes)
        || !expected.is_file()
        || expected.canonicalize().map_err(|_| ENTRY)? != expected
    {
        return Err(ENTRY.into());
    }
    if !requested.is_empty() {
        let facts = read_world_facts(root, id).map_err(|_| FACT)?;
        let assessments = classify_project_facts(root, &facts, None);
        let eligible: HashSet<_> = facts
            .iter()
            .zip(assessments)
            .filter(|(f, a)| f.entry_id == id && a.eligible)
            .map(|(f, _)| f.id.as_str())
            .collect();
        if !requested.is_subset(&eligible) {
            return Err(FACT.into());
        }
    }
    Ok(())
}

/// Bind advice to every saved story contributing to the reading order and to the exact
/// optional fact source. Only the resulting hash participates in the approval token.
pub(super) fn reader_binding(
    root: &Path,
    project: &str,
    series: &Series,
    disclosure: &Disclosure,
) -> Result<String, String> {
    let mut versions = vec![series.id.clone(), disclosure.id.clone()];
    for story in &series.story_ids {
        let scene = (story == &disclosure.at.story_id).then_some(disclosure.at.scene_id.as_str());
        versions.push(crate::services::storyboard::reader_version(root, project, story, scene)?);
    }
    if let (Some(id), Some(fact)) = (&disclosure.entry_id, &disclosure.fact_id) {
        let fingerprint = || -> Result<String, String> {
            let metadata =
                read_source_text(root, &format!("world/entries/{id}.json")).map_err(|_| ENTRY)?;
            let facts = read_source_text(root, &format!("world/entries/{id}.facts.jsonl"))
                .map_err(|_| FACT)?;
            Ok(disk_version(&[Some(&metadata), Some(&facts)]))
        };
        let before = fingerprint()?;
        check_entry(root, project, id, &HashSet::from([fact.as_str()]))?;
        check_version(Some(&before), &fingerprint()?)?;
        versions.push(before);
    }
    Ok(disk_version(&versions.iter().map(|s| Some(s.as_str())).collect::<Vec<_>>()))
}

impl PlanData {
    /// Qualify every membership by its record. A stale book in one series does not
    /// authorize assigning a new track to it. The empty ID is reserved for overviews.
    fn memberships(&self) -> impl Iterator<Item = (&str, &str)> {
        self.overviews
            .iter()
            .map(|o| ("", o.story_id.as_str()))
            .chain(self.tracks.iter().flat_map(|t| {
                std::iter::once(&t.story_id)
                    .chain(&t.story_ids)
                    .map(|id| (t.id.as_str(), id.as_str()))
            }))
            .chain(
                self.series
                    .iter()
                    .flat_map(|s| s.story_ids.iter().map(|id| (s.id.as_str(), id.as_str()))),
            )
    }

    /// Sharing one scene across beats is allowed only while it remains verifiable.
    fn assignments(&self) -> impl Iterator<Item = (&str, &str, &SceneLink)> {
        self.tracks.iter().flat_map(|t| {
            t.beats.iter().flat_map(move |b| {
                b.scenes.iter().map(move |link| (t.id.as_str(), b.id.as_str(), link))
            })
        })
    }

    /// Diff qualified assignments instead of re-reading every story on a notes-only save.
    pub(super) fn verify_changes(
        &self,
        root: &Path,
        project: &str,
        old: &Self,
    ) -> Result<(), String> {
        let mut sources = Sources::default();
        let books: HashSet<_> = old.memberships().collect();
        for pair in self.memberships() {
            if !books.contains(&pair) {
                sources.stories.insert(pair.1);
            }
        }
        let characters: HashSet<_> = old.tracks.iter().map(|t| (&t.id, &t.character_id)).collect();
        for t in &self.tracks {
            if let Some(id) = &t.character_id {
                if !characters.contains(&(&t.id, &t.character_id)) {
                    sources.entries.entry(id).or_default();
                }
            }
        }
        let links: HashSet<_> = old.assignments().collect();
        for assignment in self.assignments() {
            if !links.contains(&assignment) {
                sources.scene(assignment.2, true);
            }
        }
        let releases: HashMap<_, _> = old
            .series
            .iter()
            .flat_map(|s| s.disclosures.iter().map(|d| ((&s.id, &d.id), d)))
            .collect();
        for series in &self.series {
            for d in &series.disclosures {
                if releases.get(&(&series.id, &d.id)).copied() != Some(d) {
                    sources.disclosure(d);
                }
            }
        }
        sources.check(root, project)
    }
}
