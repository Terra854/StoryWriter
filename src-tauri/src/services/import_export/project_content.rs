// Implements backend service logic for Project content. Service modules own business rules so
// command handlers remain small and predictable.
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use uuid::Uuid;

use crate::models::document_store_create_chapters::CreateChapterRequest;
use crate::models::import_export::{
    ExportPackage, ExportProjectContentRequest, ExportProjectContentResponse, ExportedFile,
    ImportBatch, ImportCleanProjectContentRequest, ImportCleanProjectContentResponse,
    ImportExportNotice, ImportedItem,
};
use crate::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use crate::models::world_store_create_world_entries::CreateWorldEntryRequest;
use crate::models::world_store_edit_world_entries::ReadWorldEntryRequest;
use crate::services::document_store::create_chapters::create_chapter_with_content;
use crate::services::project_store::project_lifecycle;
use crate::services::world_store::create_world_categories::{
    create_world_category, read_world_categories,
};
use crate::services::world_store::create_world_entries::create_world_entry_with_content;
use crate::services::world_store::edit_world_entries::read_world_entry;

/// Implements the export project content operation for Project content.
pub fn export_project_content(
    request: ExportProjectContentRequest,
) -> Result<ExportProjectContentResponse, String> {
    let root = Path::new(&request.project_path);
    let workspace = project_lifecycle::read_workspace(root)?;
    let target = Path::new(request.target_path.trim());
    if request.target_path.trim().is_empty() {
        return Err("Choose an export folder before exporting project content.".to_string());
    }
    if !request.include_manuscripts && !request.include_world_entries {
        return Err("Choose manuscript or world content before exporting.".to_string());
    }

    let mut exported_files = Vec::new();
    let mut skipped = Vec::new();
    let mut included_ids = Vec::new();
    let story_filter = non_empty_filter(&request.story_ids);
    let document_filter = non_empty_filter(&request.document_ids);
    let world_filter = non_empty_filter(&request.world_entry_ids);

    // Bare IDs are only safe when they name one owner in the selected story set.
    if request.include_manuscripts
        && document_filter.iter().any(|id| {
            workspace
                .documents
                .iter()
                .filter(|d| {
                    &d.id == id && (story_filter.is_empty() || story_filter.contains(&d.story_id))
                })
                .take(2)
                .count()
                > 1
        })
    {
        return Err("Select a single story before exporting chapters with matching IDs.".into());
    }
    fs::create_dir_all(target).map_err(|error| error.to_string())?;
    if request.include_manuscripts {
        for document in &workspace.documents {
            if !story_filter.is_empty() && !story_filter.contains(&document.story_id) {
                continue;
            }
            if !document_filter.is_empty() && !document_filter.contains(&document.id) {
                continue;
            }
            let story_name = workspace
                .stories
                .iter()
                .find(|story| story.id == document.story_id)
                .map(|story| story.name.as_str())
                .unwrap_or("Manuscripts");
            let content = project_lifecycle::read_document(root, &document.story_id, &document.id)?;
            let relative_path = unique_export_path(
                target,
                &["manuscripts", &safe_file_name(story_name)],
                &document.title,
            );
            let body = markdown_with_title(&document.title, &content.content);
            write_export_file(target, &relative_path, &body)?;
            included_ids.push(document.id.clone());
            exported_files.push(ExportedFile {
                item_id: document.id.clone(),
                kind: "manuscript".to_string(),
                title: document.title.clone(),
                path: relative_path.to_string_lossy().to_string(),
            });
        }
    }

    for requested_id in document_filter {
        if !workspace.documents.iter().any(|document| {
            document.id == requested_id
                && (story_filter.is_empty() || story_filter.contains(&document.story_id))
        }) {
            skipped.push(ImportExportNotice {
                path: None,
                item_id: Some(requested_id),
                reason: "Requested manuscript document was not found.".to_string(),
            });
        }
    }

    if request.include_world_entries {
        for entry in &workspace.world_entries {
            if !world_filter.is_empty() && !world_filter.contains(&entry.id) {
                continue;
            }
            let category_name = workspace
                .world_categories
                .iter()
                .find(|category| category.id == entry.category_id)
                .map(|category| category.name.as_str())
                .unwrap_or("World");
            let details = read_world_entry(ReadWorldEntryRequest {
                project_path: request.project_path.clone(),
                entry_id: entry.id.clone(),
            })?;
            let relative_path =
                unique_export_path(target, &["world", &safe_file_name(category_name)], &entry.name);
            let mut body = markdown_with_title(&entry.name, &details.notes);
            if !entry.summary.trim().is_empty() {
                body = format!(
                    "# {}\n\n{}\n\n{}",
                    entry.name.trim(),
                    entry.summary.trim(),
                    details.notes.trim_start()
                )
                .trim_end()
                .to_string()
                    + "\n";
            }
            write_export_file(target, &relative_path, &body)?;
            included_ids.push(entry.id.clone());
            exported_files.push(ExportedFile {
                item_id: entry.id.clone(),
                kind: "world_entry".to_string(),
                title: entry.name.clone(),
                path: relative_path.to_string_lossy().to_string(),
            });
        }
    }

    for requested_id in world_filter {
        if !workspace.world_entries.iter().any(|entry| entry.id == requested_id) {
            skipped.push(ImportExportNotice {
                path: None,
                item_id: Some(requested_id),
                reason: "Requested world entry was not found.".to_string(),
            });
        }
    }

    let package = ExportPackage {
        id: format!("export-{}", Uuid::new_v4()),
        target_path: target.to_string_lossy().to_string(),
        included_ids,
        status: "complete".to_string(),
    };
    let manifest = json!({
        "package": &package,
        "project": {
            "id": &workspace.project_id,
            "name": &workspace.project_name,
        },
        "files": &exported_files,
        "skipped": &skipped,
    });
    fs::write(
        target.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).map_err(|error| error.to_string())? + "\n",
    )
    .map_err(|error| error.to_string())?;

    Ok(ExportProjectContentResponse {
        package,
        exported_files,
        skipped,
        workspace: project_lifecycle::read_workspace(root)?,
    })
}

/// Implements the import clean project content operation for Project content.
pub fn import_clean_project_content(
    request: ImportCleanProjectContentRequest,
) -> Result<ImportCleanProjectContentResponse, String> {
    let root = Path::new(&request.project_path);
    let workspace_before = project_lifecycle::read_workspace(root)?;
    if request.source_paths.is_empty() {
        return Err("Choose at least one clean markdown or text file to import.".to_string());
    }

    let import_as = normalize_import_mode(&request.import_as);
    let mut imported_items = Vec::new();
    let mut skipped = Vec::new();
    let mut source_paths = Vec::new();

    for source_path in request.source_paths.iter().map(|path| path.trim()).filter(|p| !p.is_empty())
    {
        source_paths.push(source_path.to_string());
        let path = Path::new(source_path);
        if !path.exists() || !path.is_file() {
            skipped.push(skipped_path(source_path, "Import source file was not found."));
            continue;
        }
        if !is_supported_import_file(path) {
            skipped.push(skipped_path(
                source_path,
                "Only clean markdown and text files can be imported.",
            ));
            continue;
        }
        let raw = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(error) => {
                skipped.push(skipped_path(source_path, &format!("Could not read file: {error}")));
                continue;
            }
        };
        let clean = clean_markdown_input(&raw);
        if clean.body.trim().is_empty() && clean.title.trim().is_empty() {
            skipped.push(skipped_path(source_path, "Import source file was empty."));
            continue;
        }
        let title = if clean.title.trim().is_empty() { file_stem_title(path) } else { clean.title };

        if import_as == "world_entry" {
            match import_world_entry(root, &request, &title, &clean.body) {
                Ok(item) => imported_items
                    .push(ImportedItem { source_path: source_path.to_string(), ..item }),
                Err(error) => skipped.push(skipped_path(source_path, &error)),
            }
        } else {
            match import_manuscript_document(root, &workspace_before, &request, &title, &clean.body)
            {
                Ok(item) => imported_items
                    .push(ImportedItem { source_path: source_path.to_string(), ..item }),
                Err(error) => skipped.push(skipped_path(source_path, &error)),
            }
        }
    }

    let status = if imported_items.is_empty() { "skipped" } else { "complete" }.to_string();
    Ok(ImportCleanProjectContentResponse {
        batch: ImportBatch { id: format!("import-{}", Uuid::new_v4()), source_paths, status },
        imported_items,
        skipped,
        workspace: project_lifecycle::read_workspace(root)?,
    })
}

/// Implements the import manuscript document operation for Project content.
fn import_manuscript_document(
    root: &Path,
    workspace: &crate::models::project_workspace::ProjectWorkspace,
    request: &ImportCleanProjectContentRequest,
    title: &str,
    body: &str,
) -> Result<ImportedItem, String> {
    let story_id = request
        .target_story_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
        .or_else(|| workspace.active_story_id.clone())
        .or_else(|| workspace.stories.first().map(|story| story.id.clone()))
        .ok_or_else(|| "Create a story before importing manuscript files.".to_string())?;
    if !workspace.stories.iter().any(|story| story.id == story_id) {
        return Err("Target story was not found.".to_string());
    }

    let created = create_chapter_with_content(
        CreateChapterRequest {
            project_path: root.to_string_lossy().to_string(),
            story_id: Some(story_id.clone()),
            title: title.trim().to_string(),
            kind: "chapter".to_string(),
            status: "draft".to_string(),
        },
        body.trim_end(),
    )?;
    Ok(ImportedItem {
        item_id: created.document.id,
        kind: "manuscript".to_string(),
        title: title.to_string(),
        source_path: String::new(),
    })
}

/// Implements the import world entry operation for Project content.
fn import_world_entry(
    root: &Path,
    request: &ImportCleanProjectContentRequest,
    title: &str,
    body: &str,
) -> Result<ImportedItem, String> {
    let category_id = ensure_import_category(root, request.world_category_id.as_deref())?;
    let created = create_world_entry_with_content(
        CreateWorldEntryRequest {
            project_path: root.to_string_lossy().to_string(),
            category_id,
            name: title.trim().to_string(),
            status: "draft".to_string(),
            summary: first_non_heading_sentence(body),
        },
        body.trim_end(),
    )?;
    Ok(ImportedItem {
        item_id: created.entry.id,
        kind: "world_entry".to_string(),
        title: title.to_string(),
        source_path: String::new(),
    })
}

/// Implements the ensure import category operation for Project content.
fn ensure_import_category(root: &Path, requested: Option<&str>) -> Result<String, String> {
    let categories = read_world_categories(root)?;
    if let Some(category_id) = requested.map(str::trim).filter(|id| !id.is_empty()) {
        if categories.iter().any(|category| category.id == category_id) {
            return Ok(category_id.to_string());
        }
        return Err("Target world category was not found.".to_string());
    }
    if let Some(category) = categories.first() {
        return Ok(category.id.clone());
    }
    let created = create_world_category(CreateWorldCategoryRequest {
        project_path: root.to_string_lossy().to_string(),
        name: "Imported".to_string(),
        plural_name: Some("Imported".to_string()),
        icon_key: "scroll".to_string(),
        accent_color: "#d4a24c".to_string(),
    })?;
    Ok(created.category.id)
}

/// Implements the non empty filter operation for Project content.
fn non_empty_filter(values: &[String]) -> HashSet<String> {
    values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect()
}

/// Implements the normalize import mode operation for Project content.
fn normalize_import_mode(value: &str) -> String {
    match value.trim() {
        "world_entry" | "world" => "world_entry".to_string(),
        _ => "manuscript".to_string(),
    }
}

/// Implements the is supported import file operation for Project content.
fn is_supported_import_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|extension| extension.to_str()).map(str::to_ascii_lowercase),
        Some(extension) if extension == "md" || extension == "markdown" || extension == "txt"
    )
}

/// Implements the clean markdown input operation for Project content.
fn clean_markdown_input(input: &str) -> CleanMarkdown {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = normalized.lines().peekable();
    let mut title = String::new();

    while let Some(line) = lines.peek() {
        if line.trim().is_empty() {
            lines.next();
            continue;
        }
        if let Some(stripped) = line.trim_start().strip_prefix("# ") {
            title = stripped.trim().to_string();
            lines.next();
        }
        break;
    }

    let body_lines: Vec<&str> = lines.collect();
    CleanMarkdown { title, body: body_lines.join("\n").trim_start().to_string() }
}

/// Carries Clean Markdown data across the Project content backend boundary.
struct CleanMarkdown {
    title: String,
    body: String,
}

/// Implements the markdown with title operation for Project content.
fn markdown_with_title(title: &str, body: &str) -> String {
    let trimmed_body = body.trim_start();
    if trimmed_body.starts_with("# ") {
        return format!("{}\n", body.trim_end());
    }
    if trimmed_body.is_empty() {
        return format!("# {}\n", title.trim());
    }
    format!("# {}\n\n{}\n", title.trim(), body.trim_end())
}

/// Implements the write export file operation for Project content.
fn write_export_file(target: &Path, relative_path: &Path, body: &str) -> Result<(), String> {
    let path = target.join(relative_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    fs::write(path, body).map_err(|error| error.to_string())
}

/// Implements the unique export path operation for Project content.
fn unique_export_path(target: &Path, dirs: &[&str], file_stem: &str) -> PathBuf {
    let mut relative = PathBuf::new();
    for dir in dirs {
        relative.push(dir);
    }
    let stem = safe_file_name(file_stem);
    let mut candidate = relative.join(format!("{stem}.md"));
    let mut suffix = 2;
    while target.join(&candidate).exists() {
        candidate = relative.join(format!("{stem}-{suffix}.md"));
        suffix += 1;
    }
    candidate
}

/// Implements the safe file name operation for Project content.
fn safe_file_name(value: &str) -> String {
    let mut out = String::new();
    let mut last_separator = false;
    for ch in value.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_separator = false;
        } else if ch == ' ' || ch == '-' || ch == '_' {
            if !last_separator {
                out.push('-');
                last_separator = true;
            }
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "untitled".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Implements the file stem title operation for Project content.
fn file_stem_title(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .map(|stem| stem.replace(['-', '_'], " "))
        .map(|stem| {
            let trimmed = stem.trim();
            if trimmed.is_empty() {
                "Untitled".to_string()
            } else {
                trimmed.to_string()
            }
        })
        .unwrap_or_else(|| "Untitled".to_string())
}

/// Implements the first non heading sentence operation for Project content.
fn first_non_heading_sentence(body: &str) -> String {
    let text = body
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect::<Vec<_>>()
        .join(" ");
    let sentence = text.split_terminator(['.', '?', '!']).next().unwrap_or(text.as_str()).trim();
    sentence.chars().take(180).collect()
}

/// Implements the skipped path operation for Project content.
fn skipped_path(path: &str, reason: &str) -> ImportExportNotice {
    ImportExportNotice { path: Some(path.to_string()), item_id: None, reason: reason.to_string() }
}
