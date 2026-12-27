// Implements project search behavior for Index. Search data is derived from project files and
// can be rebuilt when content changes.
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use super::retrieval::read_owned_text;
use crate::models::manuscript_document::ManuscriptDocument;
use crate::models::project_workspace::ProjectWorkspace;
use crate::models::search_result::{
    SearchFilterOption, SearchFilterOptionsRequest, SearchFilterOptionsResponse, SearchFilters,
    SearchLoadedDocument, SearchQueryRequest, SearchResponse, SearchResult,
};
use crate::models::world_entry::WorldEntry;
use crate::services::markdown_projection::readable_markdown_snippet;
use crate::services::project_store::project_lifecycle;

/// Defines the DEFAULT LIMIT constant used by Index.
const DEFAULT_LIMIT: usize = 50;
/// Defines the MAX LIMIT constant used by Index.
const MAX_LIMIT: usize = 200;

/// Implements the search project operation for Index.
pub fn search_project(request: SearchQueryRequest) -> Result<SearchResponse, String> {
    let root = Path::new(&request.project_path);
    let workspace = project_lifecycle::read_workspace(root)?;
    let query = request.query.trim().to_string();
    let limit = request.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);

    if query.is_empty() {
        return Ok(SearchResponse {
            query,
            result_count: 0,
            results: Vec::new(),
            filters: request.filters,
        });
    }

    let loaded_documents = loaded_document_map(request.loaded_documents);
    let mut results = Vec::new();

    for document in &workspace.documents {
        if !matches_document_filters(document, &request.filters) {
            continue;
        }
        if let Some(result) =
            manuscript_result(root, &workspace, document, &query, &loaded_documents)?
        {
            results.push(result);
        }
    }

    for entry in &workspace.world_entries {
        if !matches_world_entry_filters(entry, &request.filters) {
            continue;
        }
        if let Some(result) =
            world_entry_result(root, &workspace, entry, &query, &loaded_documents)?
        {
            results.push(result);
        }
    }

    results.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
    });
    results.truncate(limit);

    Ok(SearchResponse { query, result_count: results.len(), results, filters: request.filters })
}

/// Implements the search filter options operation for Index.
pub fn search_filter_options(
    request: SearchFilterOptionsRequest,
) -> Result<SearchFilterOptionsResponse, String> {
    use crate::services::world_store::fact_policy::{classify_chronology_event, read_world_facts};
    let root = Path::new(&request.project_path);
    let workspace = project_lifecycle::read_workspace(root)?;
    let mut status_counts = BTreeMap::<String, usize>::new();
    let mut fact_counts = BTreeMap::<String, usize>::new();

    for document in &workspace.documents {
        *status_counts.entry(document.status.clone()).or_default() += 1;
    }
    for entry in &workspace.world_entries {
        *status_counts.entry(entry.status.clone()).or_default() += 1;
        // The query reports failures separately. Never count malformed files as verified records.
        if let Ok(facts) = read_world_facts(root, &entry.id) {
            for fact in facts.into_iter().filter(|fact| fact.entry_id == entry.id) {
                *status_counts.entry(fact.status).or_default() += 1;
                *fact_counts.entry(entry.category_id.clone()).or_default() += 1;
            }
        }
    }
    for event in &workspace.timeline_events {
        *status_counts
            .entry(
                classify_chronology_event(event, &workspace.timeline_events, None).classification,
            )
            .or_default() += 1;
    }

    Ok(SearchFilterOptionsResponse {
        content_types: vec![
            SearchFilterOption {
                id: "manuscript".to_string(),
                label: "Manuscripts".to_string(),
                count: workspace.documents.len(),
            },
            SearchFilterOption {
                id: "world_entry".to_string(),
                label: "World entries".to_string(),
                count: workspace.world_entries.len(),
            },
            SearchFilterOption {
                id: "world_fact".into(),
                label: "World facts".into(),
                count: fact_counts.values().sum(),
            },
            SearchFilterOption {
                id: "timeline_event".into(),
                label: "Timeline events".into(),
                count: workspace.timeline_events.len(),
            },
        ],
        stories: workspace
            .stories
            .iter()
            .map(|story| SearchFilterOption {
                id: story.id.clone(),
                label: story.name.clone(),
                count: workspace
                    .documents
                    .iter()
                    .filter(|document| document.story_id == story.id)
                    .count(),
            })
            .collect(),
        categories: workspace
            .world_categories
            .iter()
            .map(|category| SearchFilterOption {
                id: category.id.clone(),
                label: category.name.clone(),
                count: workspace
                    .world_entries
                    .iter()
                    .filter(|entry| entry.category_id == category.id)
                    .count()
                    + fact_counts.get(&category.id).copied().unwrap_or(0),
            })
            .collect(),
        statuses: status_counts
            .into_iter()
            .map(|(status, count)| SearchFilterOption {
                id: status.clone(),
                label: title_case(&status),
                count,
            })
            .collect(),
    })
}

/// Implements the search text operation for Index.
pub fn search_text(haystack: &str, query: &str) -> Vec<SearchResult> {
    let Some(hit) = find_match(haystack, query) else {
        return Vec::new();
    };

    vec![SearchResult {
        id: "match-1".to_string(),
        target_type: "document".to_string(),
        target_id: "active".to_string(),
        story_id: None,
        document_id: None,
        entry_id: None,
        category_id: None,
        status: None,
        title: "Active document".to_string(),
        source_label: "Active document".to_string(),
        snippet: snippet_around(haystack, hit.start, hit.end),
        line: Some(line_number(haystack, hit.start)),
        match_start: Some(haystack[..hit.start].encode_utf16().count()),
        match_end: Some(haystack[..hit.end].encode_utf16().count()),
        open_target_id: "active".to_string(),
        is_open_editor_version: false,
        score: 100,
    }]
}

/// Implements the manuscript result operation for Index.
fn manuscript_result(
    root: &Path,
    workspace: &ProjectWorkspace,
    document: &ManuscriptDocument,
    query: &str,
    loaded_documents: &HashMap<String, SearchLoadedDocument>,
) -> Result<Option<SearchResult>, String> {
    let key = manuscript_key(&document.story_id, &document.id);
    let loaded = loaded_documents.get(&key);
    let title = loaded.map(|loaded| loaded.title.as_str()).unwrap_or(&document.title);
    let content = match loaded {
        Some(loaded) => loaded.content.clone(),
        None => read_owned_text(root, &document.content_path, &document.story_id, &document.id)?,
    };
    let story_name = workspace
        .stories
        .iter()
        .find(|story| story.id == document.story_id)
        .map(|story| story.name.as_str())
        .unwrap_or("Story");
    let metadata = format!("{title}\n{story_name}\n{}\n{}", document.kind, document.status);
    let content_hit = find_match(&content, query);
    let metadata_hit = find_match(&metadata, query);
    let Some(hit) = content_hit.or(metadata_hit) else {
        return Ok(None);
    };
    let content_match = content_hit.is_some();
    let score = if find_match(title, query).is_some() {
        130
    } else if content_match {
        100
    } else {
        70
    };

    let target_id = format!("{}:{}", document.story_id, document.id);
    Ok(Some(SearchResult {
        id: format!("manuscript:{}:{}:{}", document.story_id, document.id, hit.start),
        target_type: "manuscript".to_string(),
        target_id: target_id.clone(),
        story_id: Some(document.story_id.clone()),
        document_id: Some(document.id.clone()),
        entry_id: None,
        category_id: None,
        status: Some(document.status.clone()),
        title: title.to_string(),
        source_label: story_name.to_string(),
        snippet: if content_match {
            snippet_around(&content, hit.start, hit.end)
        } else {
            snippet_around(&metadata, hit.start, hit.end)
        },
        line: content_match.then(|| line_number(&content, hit.start)),
        match_start: content_match.then(|| content[..hit.start].encode_utf16().count()),
        match_end: content_match.then(|| content[..hit.end].encode_utf16().count()),
        open_target_id: target_id,
        is_open_editor_version: loaded.is_some(),
        score,
    }))
}

/// Implements the world entry result operation for Index.
fn world_entry_result(
    root: &Path,
    workspace: &ProjectWorkspace,
    entry: &WorldEntry,
    query: &str,
    loaded_documents: &HashMap<String, SearchLoadedDocument>,
) -> Result<Option<SearchResult>, String> {
    let key = world_entry_key(&entry.id);
    let loaded = loaded_documents.get(&key);
    let title = loaded.map(|loaded| loaded.title.as_str()).unwrap_or(&entry.name);
    let notes = match loaded {
        Some(loaded) => loaded.content.clone(),
        None => read_owned_text(root, &entry.notes_path, "world-entry", &entry.id)?,
    };
    let category_name = workspace
        .world_categories
        .iter()
        .find(|category| category.id == entry.category_id)
        .map(|category| category.name.as_str())
        .unwrap_or("World");
    let aliases = entry.aliases.join(", ");
    // A visible blank note must not resurrect the saved prose through its derived summary.
    let summary = if loaded.is_none() { entry.summary.as_str() } else { "" };
    let metadata = format!("{title}\n{category_name}\n{}\n{}\n{aliases}", entry.status, summary);
    let notes_hit = find_match(&notes, query);
    let metadata_hit = find_match(&metadata, query);
    let Some(hit) = notes_hit.or(metadata_hit) else {
        return Ok(None);
    };
    let notes_match = notes_hit.is_some();
    let score = if find_match(title, query).is_some() {
        125
    } else if find_match(summary, query).is_some() {
        95
    } else if notes_match {
        90
    } else {
        65
    };

    let target_id = format!("world-entry:{}", entry.id);
    Ok(Some(SearchResult {
        id: format!("world-entry:{}:{}", entry.id, hit.start),
        target_type: "world_entry".to_string(),
        target_id: target_id.clone(),
        story_id: None,
        document_id: None,
        entry_id: Some(entry.id.clone()),
        category_id: Some(entry.category_id.clone()),
        status: Some(entry.status.clone()),
        title: title.to_string(),
        source_label: category_name.to_string(),
        snippet: if notes_match {
            snippet_around(&notes, hit.start, hit.end)
        } else {
            snippet_around(&metadata, hit.start, hit.end)
        },
        line: notes_match.then(|| line_number(&notes, hit.start)),
        match_start: notes_match.then(|| notes[..hit.start].encode_utf16().count()),
        match_end: notes_match.then(|| notes[..hit.end].encode_utf16().count()),
        open_target_id: target_id,
        is_open_editor_version: loaded.is_some(),
        score,
    }))
}

/// Implements the loaded document map operation for Index.
fn loaded_document_map(
    loaded_documents: Vec<SearchLoadedDocument>,
) -> HashMap<String, SearchLoadedDocument> {
    let mut documents = HashMap::new();
    for document in loaded_documents {
        if document.story_id == "world-entry"
            || document.target_type.as_deref() == Some("world_entry")
        {
            documents.insert(world_entry_key(&document.document_id), document);
        } else {
            documents.insert(manuscript_key(&document.story_id, &document.document_id), document);
        }
    }
    documents
}

/// Implements the matches document filters operation for Index.
fn matches_document_filters(document: &ManuscriptDocument, filters: &SearchFilters) -> bool {
    matches_content_type("manuscript", filters)
        && filters.category_ids.is_empty()
        && matches_filter(&document.story_id, &filters.story_ids)
        && matches_filter(&document.status, &filters.statuses)
}

/// Implements the matches world entry filters operation for Index.
fn matches_world_entry_filters(entry: &WorldEntry, filters: &SearchFilters) -> bool {
    matches_content_type("world_entry", filters)
        && filters.story_ids.is_empty()
        && matches_filter(&entry.category_id, &filters.category_ids)
        && matches_filter(&entry.status, &filters.statuses)
}

/// Implements the matches content type operation for Index.
fn matches_content_type(value: &str, filters: &SearchFilters) -> bool {
    filters.content_types.is_empty() || filters.content_types.iter().any(|filter| filter == value)
}

/// Implements the matches filter operation for Index.
fn matches_filter(value: &str, filters: &[String]) -> bool {
    filters.is_empty() || filters.iter().any(|filter| filter == value)
}

/// Carries Match Span data across the Index backend boundary.
#[derive(Clone, Copy)]
struct MatchSpan {
    start: usize,
    end: usize,
}

/// Implements the find match operation for Index.
fn find_match(haystack: &str, query: &str) -> Option<MatchSpan> {
    let query = query.trim();
    if query.is_empty() {
        return None;
    }
    super::retrieval::matches_original(haystack, query)
        .first()
        .map(|&(start, end)| MatchSpan { start, end })
}

/// Implements the snippet around operation for Index.
fn snippet_around(content: &str, start: usize, end: usize) -> String {
    let start_char = char_index_at_byte(content, start).saturating_sub(48);
    let end_char = (char_index_at_byte(content, end) + 72).min(content.chars().count());
    let mut snippet = content
        .chars()
        .skip(start_char)
        .take(end_char.saturating_sub(start_char))
        .collect::<String>()
        .replace('\n', " ");
    snippet = snippet.split_whitespace().collect::<Vec<_>>().join(" ");
    snippet = readable_markdown_snippet(&snippet);
    if start_char > 0 {
        snippet = format!("...{snippet}");
    }
    if end_char < content.chars().count() {
        snippet.push_str("...");
    }
    snippet
}

/// Implements the char index at byte operation for Index.
fn char_index_at_byte(content: &str, byte_index: usize) -> usize {
    content.char_indices().take_while(|(index, _)| *index < byte_index).count()
}

/// Implements the line number operation for Index.
fn line_number(content: &str, byte_index: usize) -> usize {
    content
        .char_indices()
        .take_while(|(index, _)| *index < byte_index)
        .filter(|(_, character)| *character == '\n')
        .count()
        + 1
}

/// Implements the manuscript key operation for Index.
fn manuscript_key(story_id: &str, document_id: &str) -> String {
    format!("manuscript:{story_id}:{document_id}")
}

/// Implements the world entry key operation for Index.
fn world_entry_key(entry_id: &str) -> String {
    format!("world-entry:{entry_id}")
}

/// Implements the title case operation for Index.
fn title_case(value: &str) -> String {
    let mut words =
        value.split(['_', '-', ' ']).filter(|word| !word.is_empty()).collect::<Vec<_>>();
    if words.is_empty() {
        return "Unknown".to_string();
    }
    let mut output = Vec::with_capacity(words.len());
    for word in words.drain(..) {
        let mut chars = word.chars();
        let Some(first) = chars.next() else {
            continue;
        };
        output.push(format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase()));
    }
    output.join(" ")
}
