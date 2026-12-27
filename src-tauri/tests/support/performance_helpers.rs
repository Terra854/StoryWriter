// Builds deterministic benchmark projects and assertions for backend performance tests.
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use storytelling_ai_canvas_lib::models::manuscript_document::ManuscriptDocument;
use storytelling_ai_canvas_lib::models::world_entry::WorldEntry;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::services::project_store::manifest_repository::read_manifest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;

/// Defines the STORY ID constant used by Performance helpers.
pub const STORY_ID: &str = "story-main";
/// Defines the FIRST DOCUMENT ID constant used by Performance helpers.
pub const FIRST_DOCUMENT_ID: &str = "chapter-1";

/// Carries Benchmark Project data across the Performance helpers backend boundary.
pub struct BenchmarkProject {
    pub _parent: tempfile::TempDir,
    pub project_path: String,
}

/// Creates a deterministic benchmark project with manuscript and worldbuilding data.
pub fn create_benchmark_project(
    name: &str,
    document_count: usize,
    world_entry_count: usize,
    target_query: &str,
) -> BenchmarkProject {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), name).expect("create project");
    let manifest = read_manifest(&project.path).expect("manifest");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;

    let first_content = format!(
        "# Chapter 1\n\nBenchmark Entity 0999 carries the {target_query} through the opening scene.\n\n{}",
        paragraph_block(20),
    );
    project_lifecycle::save_document_with_title_without_revision(
        &project.path,
        STORY_ID,
        FIRST_DOCUMENT_ID,
        &first_content,
        Some("Chapter 1"),
    )
    .expect("seed first document");

    for index in 2..=document_count {
        let document_id = format!("chapter-{index}");
        let title = format!("Chapter {index}");
        let content = format!("# {title}\n\n{}\n", paragraph_block(24));
        write_story_document(
            Path::new(&project.path),
            &manifest.id,
            &document_id,
            &title,
            index as i32,
            &content,
        );
    }

    for index in 0..world_entry_count {
        let entry_id = format!("entry_benchmark_{index:04}");
        let name = format!("Benchmark Entity {index:04}");
        let summary = if index + 1 == world_entry_count {
            format!("Target context carrying {target_query}.")
        } else {
            format!("Benchmark profile {index:04} with neutral project details.")
        };
        let notes = if index + 1 == world_entry_count {
            format!("The {name} record contains the full {target_query} reference.")
        } else {
            format!("Notes for {name}.")
        };
        write_world_entry(
            Path::new(&project.path),
            &manifest.id,
            &category.id,
            &entry_id,
            &name,
            &summary,
            &notes,
        );
    }

    BenchmarkProject { _parent: parent, project_path: project.path }
}

/// Asserts that a performance guard completed within its planned threshold.
pub fn assert_elapsed(label: &str, started: Instant, limit: Duration) -> Duration {
    let elapsed = started.elapsed();
    eprintln!("PERF {label}: {}ms (limit {}ms)", elapsed.as_millis(), limit.as_millis());
    assert!(
        elapsed <= limit,
        "{label} took {}ms, expected <= {}ms",
        elapsed.as_millis(),
        limit.as_millis()
    );
    elapsed
}

/// Builds repeated prose paragraphs for deterministic performance fixtures.
pub fn paragraph_block(paragraphs: usize) -> String {
    (0..paragraphs)
        .map(|index| {
            format!(
                "Paragraph {index} keeps a local-first benchmark chapter readable, searchable, and representative of ordinary manuscript prose without relying on external fixtures."
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Writes one manuscript document and its metadata into the benchmark project.
fn write_story_document(
    root: &Path,
    project_id: &str,
    document_id: &str,
    title: &str,
    display_order: i32,
    content: &str,
) {
    let now = project_lifecycle::now_rfc3339();
    let markdown_path = format!("stories/{STORY_ID}/manuscript/{document_id}.md");
    let metadata_path = format!("stories/{STORY_ID}/manuscript/{document_id}.json");
    fs::write(root.join(&markdown_path), content).expect("write manuscript");
    let document = ManuscriptDocument {
        id: document_id.to_string(),
        story_id: STORY_ID.to_string(),
        title: title.to_string(),
        kind: "chapter".to_string(),
        status: "draft".to_string(),
        content_path: markdown_path,
        metadata_path,
        display_order,
        word_count: count_words(content),
        scene_count: 0,
        entity_links: Vec::new(),
        pinned: false,
        created_at: now.clone(),
        updated_at: now,
        last_saved_at: None,
    };
    write_json(
        root.join("stories").join(STORY_ID).join("manuscript").join(format!("{document_id}.json")),
        &document,
    );
    let _ = project_id;
}

/// Writes one world entry note and its metadata into the benchmark project.
fn write_world_entry(
    root: &Path,
    project_id: &str,
    category_id: &str,
    entry_id: &str,
    name: &str,
    summary: &str,
    notes: &str,
) {
    let entry = WorldEntry {
        id: entry_id.to_string(),
        project_id: project_id.to_string(),
        category_id: category_id.to_string(),
        name: name.to_string(),
        aliases: Vec::new(),
        status: "canon".to_string(),
        summary: summary.to_string(),
        notes_path: format!("world/entries/{entry_id}.md"),
        pinned: false,
    };
    write_json(root.join("world").join("entries").join(format!("{entry_id}.json")), &entry);
    fs::write(root.join(&entry.notes_path), notes).expect("write world entry notes");
}

/// Writes pretty JSON fixture data to disk for benchmark projects.
fn write_json(path: impl AsRef<Path>, value: &impl serde::Serialize) {
    let contents = serde_json::to_string_pretty(value).expect("serialize json");
    fs::write(path, format!("{contents}\n")).expect("write json");
}

/// Counts words in generated fixture prose for benchmark metadata.
fn count_words(content: &str) -> usize {
    content
        .split_whitespace()
        .filter(|word| word.chars().any(|character| character.is_alphanumeric()))
        .count()
}

/// Publish an observation without turning a particular machine's latency into a failure.
#[allow(dead_code)]
pub fn observe<T>(label: &str, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let value = work();
    eprintln!("PERF {label}: {}ms", start.elapsed().as_millis());
    value
}
