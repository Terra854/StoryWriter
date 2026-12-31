//! Saved-only projection for planning, reader cutoffs and coverage. Nothing here invents scene
//! identities or returns manuscript text, quotations, private synopses or arbitrary extensions.
use crate::models::{manuscript_document::ManuscriptDocument, story_memory::source_version};
use crate::services::{
    document_store::{
        scene_boundaries::ranges,
        scene_records::{Collection, Record},
        scenes::verify_story,
        word_and_scene_counts::word_count,
    },
    project_store::{atomic_write::disk_version, project_lifecycle::manuscript_metadata_path},
};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::Read,
    path::Path,
};

const MIB: u64 = 1024 * 1024;
const MAX_CHAPTERS: usize = 4096;
const MAX_CARDS: usize = 20_000;
const MAX_DIRECTORY: usize = 16_384;
const LIMIT: &str = "Board limit reached. Review up to 4,096 chapters, 20,000 cards, 32 MiB of source and 16 MiB of summaries per story.";
const INCOMPLETE: &str =
    "Scene identity cannot be verified. Refresh or repair the saved story before linking.";

/// Coordinates are raw UTF-16 offsets for navigation in the exact version only.
#[derive(Serialize)]
struct Card {
    story_id: String,
    chapter_id: String,
    chapter_title: String,
    version: String,
    scene_id: Option<String>,
    index: Option<usize>,
    start: Option<usize>,
    end: Option<usize>,
    label: String,
    plan: Value,
    words: usize,
    state: &'static str,
}

/// Empty chapters remain valid destinations even though they have no cards.
#[derive(Serialize)]
struct Chapter {
    id: String,
    title: String,
    version: String,
    #[serde(skip)]
    order: i32,
}

/// All omissions are explicit. A partial inventory can inform a writer but cannot prove identity.
#[derive(Default, Serialize)]
pub struct BoardData {
    cards: Vec<Card>,
    chapters: Vec<Chapter>,
    omissions: Vec<String>,
}

/// Charge even malformed inputs against the aggregate budget. Check size before allocating and
/// bound the open read too, so concurrent file growth cannot defeat the preflight.
fn read_text(path: &Path, remaining: &mut u64, individual: u64) -> Result<String, String> {
    let meta = fs::symlink_metadata(path).map_err(|_| "Unavailable saved file.")?;
    if !meta.is_file() {
        return Err("Unsafe saved file.".into());
    }
    if meta.len() > individual {
        return Err("Board supports 4 MiB of prose and 1 MiB of metadata per chapter.".into());
    }
    *remaining = remaining.checked_sub(meta.len()).ok_or(LIMIT)?;
    let mut text = String::new();
    fs::File::open(path)
        .and_then(|file| file.take(meta.len() + 1).read_to_string(&mut text))
        .map_err(|_| "Cannot read saved chapter.")?;
    if text.len() as u64 != meta.len() {
        return Err("Saved file changed. Refresh.".into());
    }
    Ok(text)
}

/// Retain only authored fields needed by the board and coverage reports. Plans remain untouched
/// on disk. In particular, a date change uses a partial patch and never replaces a synopsis.
fn summary(record: Option<&Record>) -> Value {
    let mut out = json!({});
    if let Some(record) = record {
        for key in [
            "title",
            "status",
            "year",
            "event",
            "offset",
            "time_order",
            "pov",
            "location",
            "participants",
        ] {
            if let Some(value) = record.plan.get(key) {
                out[key] = value.clone();
            }
        }
    }
    out
}

/// Project one chapter at a time. A verified empty scene ID is never synthesized from an ordinal.
fn project_chapter(
    root: &Path,
    story: &str,
    id: &str,
    bytes: &mut u64,
    capacity: usize,
) -> Result<(Chapter, Vec<Card>), String> {
    let path = manuscript_metadata_path(root, story, id)?;
    let raw = read_text(&path, bytes, MIB)?;
    let doc: ManuscriptDocument =
        serde_json::from_str(&raw).map_err(|_| "Invalid chapter descriptor.")?;
    if doc.story_id != story
        || doc.id != id
        || root.join(&doc.metadata_path) != path
        || root.join(&doc.content_path) != path.with_extension("md")
        || Path::new(&doc.metadata_path).is_absolute()
        || Path::new(&doc.content_path).is_absolute()
    {
        return Err("Chapter ownership changed.".into());
    }
    let body = read_text(&path.with_extension("md"), bytes, 4 * MIB)?;
    // Bound delimiter-dense inputs before constructing spans or hashing individual passages.
    if body.bytes().filter(|c| matches!(c, b'\r' | b'\n')).take(200_001).count() > 200_000 {
        return Err("Chapter exceeds the board limit of 200,000 line separators.".into());
    }
    let spans = ranges(&body);
    if spans.len() > capacity {
        return Err(LIMIT.into());
    }
    let metadata: Value = serde_json::from_str(&raw).map_err(|_| "Invalid chapter data.")?;
    let mut assigned = HashSet::new();
    // Conflicting claims to the same passage cannot safely be resolved by record order.
    if metadata["scene_structure"]["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| row["index"].as_u64())
        .any(|i| !assigned.insert(i))
    {
        return Err("Ambiguous plans claim one passage. Repair the chapter in the outline.".into());
    }
    let data = Collection::read(&metadata, &body)?;
    let by_index: HashMap<_, _> =
        data.records.iter().filter_map(|r| r.index.map(|i| (i, r))).collect();
    if spans.len() + data.records.len() - by_index.len() > capacity {
        return Err(LIMIT.into());
    }
    let chapter = Chapter {
        id: id.to_owned(),
        title: doc.title.chars().take(180).collect(),
        order: doc.display_order,
        version: disk_version(&[Some(&raw), Some(&body)]),
    };
    let mut cards = Vec::new();
    let card = |record: Option<&Record>, index: Option<usize>, state| {
        let plan = summary(record);
        let fallback = match index {
            Some(i) => format!("Scene {}", i + 1),
            None => {
                if state == "planned" { "Planned scene" } else { "Unresolved scene" }.to_owned()
            }
        };
        let label = plan["title"]
            .as_str()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(|v| v.chars().take(180).collect())
            .unwrap_or(fallback);
        Card {
            story_id: story.to_owned(),
            chapter_id: id.to_owned(),
            chapter_title: chapter.title.clone(),
            version: chapter.version.clone(),
            scene_id: record.map(|r| r.id.clone()),
            index,
            label,
            plan,
            words: 0,
            start: None,
            end: None,
            state,
        }
    };
    let mut cursor = 0;
    let mut units = 0;
    let mut counts = BTreeMap::new();
    let detached = data.records.len() > by_index.len();
    for (i, span) in spans.into_iter().enumerate() {
        let prose = &body[span.clone()];
        if detached {
            *counts.entry(source_version(prose)).or_insert(0) += 1;
        }
        let mut row = card(by_index.get(&i).copied(), Some(i), "written");
        units += body[cursor..span.start].encode_utf16().count();
        row.start = Some(units);
        units += prose.encode_utf16().count();
        row.end = Some(units);
        row.words = word_count(prose);
        cursor = span.end;
        cards.push(row);
    }
    for record in data.records.iter().filter(|r| r.index.is_none()) {
        let state = if record.is_unwritten() {
            "planned"
        } else if record.disputed(&counts) {
            "ambiguous"
        } else {
            "detached"
        };
        cards.push(card(Some(record), None, state));
    }
    Ok((chapter, cards))
}

/// Use the caller's project lock, including when validating a link during a planning write.
pub(crate) fn read_locked(root: &Path, project: &str, story: &str) -> Result<BoardData, String> {
    let folder = manuscript_metadata_path(root, story, "owner")?;
    let dir = folder.parent().ok_or(INCOMPLETE)?;
    let descriptor = dir.parent().ok_or(INCOMPLETE)?.join("story.json");
    if fs::symlink_metadata(descriptor).map_err(|_| INCOMPLETE)?.len() > MIB {
        return Err(LIMIT.into());
    }
    verify_story(root, project, story)?;
    if dir.canonicalize().map_err(|_| INCOMPLETE)?
        != root
            .canonicalize()
            .map_err(|_| INCOMPLETE)?
            .join("stories")
            .join(story)
            .join("manuscript")
    {
        return Err(INCOMPLETE.into());
    }
    let mut board = BoardData::default();
    let mut ids = HashSet::new();
    let mut prose = HashSet::new();
    for (i, item) in fs::read_dir(dir).map_err(|_| INCOMPLETE)?.enumerate() {
        if i >= MAX_DIRECTORY {
            return Err("Board folder exceeds 16,384 entries.".into());
        }
        let name =
            item.map_err(|_| INCOMPLETE)?.file_name().into_string().map_err(|_| INCOMPLETE)?;
        if let Some(id) = name.strip_suffix(".json") {
            ids.insert(id.to_owned());
        }
        if let Some(id) = name.strip_suffix(".md") {
            prose.insert(id.to_owned());
        }
    }
    if ids.len() > MAX_CHAPTERS {
        return Err(LIMIT.into());
    }
    let missing = prose.difference(&ids).count();
    if missing > 0 {
        board.omissions.push(format!("{missing} manuscript files have no chapter descriptor."));
    }
    let mut files = ids.into_iter().collect::<Vec<_>>();
    files.sort();
    let mut bytes = 32 * MIB;
    let mut available = MAX_CARDS;
    let mut output = 16 * MIB as usize;
    let mut chapters = Vec::new();
    for id in files {
        match project_chapter(root, story, &id, &mut bytes, available) {
            Ok((chapter, cards)) => {
                let size = serde_json::to_vec(&(&chapter, &cards)).map_err(|_| INCOMPLETE)?.len();
                let Some(left) = output.checked_sub(size) else {
                    board.omissions.push(LIMIT.into());
                    break;
                };
                output = left;
                available -= cards.len();
                chapters.push((chapter, cards));
            }
            Err(reason) if reason == LIMIT => {
                board.omissions.push(LIMIT.into());
                break;
            }
            Err(reason) => board.omissions.push(format!("{id} · {reason}")),
        }
    }
    chapters.sort_by(|a, b| (a.0.order, &a.0.id).cmp(&(b.0.order, &b.0.id)));
    let mut seen = HashSet::new();
    let mut duplicate = HashSet::new();
    for (chapter, cards) in chapters {
        for card in &cards {
            if let Some(id) = &card.scene_id {
                if !seen.insert(id.clone()) {
                    duplicate.insert(id.clone());
                }
            }
        }
        board.chapters.push(chapter);
        board.cards.extend(cards);
    }
    for card in &mut board.cards {
        if card.scene_id.as_ref().is_some_and(|id| duplicate.contains(id)) {
            card.state = "ambiguous";
        }
    }
    Ok(board)
}

/// A chapter is repair evidence, never a substitute for the durable story-scoped ID. New links
/// must use the actual current chapter. The planning store preserves unchanged links after moves.
pub(crate) fn check_scene_links(
    root: &Path,
    project: &str,
    story: &str,
    allow_planned: bool,
    links: &[(&str, &str)],
) -> Result<(), String> {
    if links.is_empty() {
        return Ok(());
    }
    let board = read_locked(root, project, story)?;
    let valid: HashSet<_> = board
        .cards
        .iter()
        .filter(|c| c.state == "written" || (allow_planned && c.state == "planned"))
        .filter_map(|c| c.scene_id.as_deref().map(|id| (c.chapter_id.as_str(), id)))
        .collect();
    if !board.omissions.is_empty() || links.iter().any(|pair| !valid.contains(pair)) {
        return Err(INCOMPLETE.into());
    }
    Ok(())
}

/// Bind disclosure approval to every saved chapter version and order in this story. The reader
/// may follow a uniquely moved scene but never a copied identity or a partial inventory.
pub(crate) fn reader_version(
    root: &Path,
    project: &str,
    story: &str,
    scene_id: Option<&str>,
) -> Result<String, String> {
    let board = read_locked(root, project, story)?;
    if !board.omissions.is_empty()
        || board.cards.iter().any(|c| c.state == "ambiguous")
        || scene_id.is_some_and(|id| {
            !board.cards.iter().any(|c| {
                c.scene_id.as_deref() == Some(id) && c.state == "written" && c.index.is_some()
            })
        })
    {
        return Err(INCOMPLETE.into());
    }
    Ok(source_version(&serde_json::to_string(&board).map_err(|_| INCOMPLETE)?))
}

#[cfg(test)]
mod tests;
