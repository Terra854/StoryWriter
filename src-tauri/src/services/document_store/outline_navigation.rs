// Implements manuscript and document-store behavior for Outline navigation. Service functions
// own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_outline_navigation::{
    OutlineNavigationItem, OutlineNavigationRequest, OutlineNavigationResponse,
};
use crate::services::markdown_projection::readable_markdown_text;

/// Implements the outline navigation operation for Outline navigation.
pub fn outline_navigation(
    request: OutlineNavigationRequest,
) -> Result<OutlineNavigationResponse, String> {
    let enabled = request.enabled.unwrap_or(true);
    let items = if enabled { parse_outline_items(&request.content) } else { Vec::new() };

    Ok(OutlineNavigationResponse {
        document_key: request.document_key,
        document_title: request
            .document_title
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("Untitled document")
            .to_string(),
        enabled,
        items,
    })
}

/// Implements the parse outline items operation for Outline navigation.
pub fn parse_outline_items(content: &str) -> Vec<OutlineNavigationItem> {
    let mut items = Vec::new();
    let mut position = 0usize;
    let mut scene_number = 0usize;
    let mut in_code_fence = false;

    for (index, line) in content.split('\n').enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim();
        let leading = line.len() - line.trim_start().len();

        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            position += line.len() + line_break_len(content, position, line.len());
            continue;
        }

        if !in_code_fence && !trimmed.is_empty() {
            if let Some((level, title)) = parse_heading(line) {
                let marker = format!("H{level}");
                items.push(OutlineNavigationItem {
                    id: format!("heading-{line_number}-{}", items.len()),
                    kind: "heading".to_string(),
                    level,
                    title,
                    marker,
                    line: line_number,
                    position: position + leading,
                });
            } else if is_scene_break(trimmed) {
                scene_number += 1;
                items.push(OutlineNavigationItem {
                    id: format!("scene-{line_number}-{}", items.len()),
                    kind: "scene".to_string(),
                    level: 2,
                    title: format!("Scene break {scene_number}"),
                    marker: "SCN".to_string(),
                    line: line_number,
                    position: position + leading,
                });
            } else if let Some(title) = parse_plain_scene_marker(trimmed) {
                items.push(OutlineNavigationItem {
                    id: format!("scene-marker-{line_number}-{}", items.len()),
                    kind: "scene".to_string(),
                    level: 2,
                    title,
                    marker: "SCN".to_string(),
                    line: line_number,
                    position: position + leading,
                });
            }
        }

        position += line.len() + line_break_len(content, position, line.len());
    }

    items
}

/// Implements the parse heading operation for Outline navigation.
fn parse_heading(line: &str) -> Option<(usize, String)> {
    let trimmed = line.trim_start();
    let level = trimmed.chars().take_while(|character| *character == '#').count();
    if !(1..=6).contains(&level) || trimmed.chars().nth(level) != Some(' ') {
        return None;
    }

    let mut title = trimmed[level + 1..].trim();
    while title.ends_with('#') {
        title = title[..title.len() - 1].trim_end();
    }
    let readable = readable_markdown_text(title);
    if readable.is_empty() {
        None
    } else {
        Some((level, readable))
    }
}

/// Implements the parse plain scene marker operation for Outline navigation.
fn parse_plain_scene_marker(line: &str) -> Option<String> {
    let lowered = line.to_ascii_lowercase();
    let prefix = if lowered.starts_with("scene ") {
        "Scene"
    } else if lowered.starts_with("chapter ") {
        "Chapter"
    } else {
        return None;
    };
    let rest = line[prefix.len()..].trim();
    if rest.is_empty() {
        return None;
    }
    let mut split =
        rest.splitn(2, |character: char| character == ':' || character == '.' || character == '-');
    let number = split.next()?.trim();
    if !number.chars().all(|character| character.is_ascii_alphanumeric()) {
        return None;
    }
    let suffix = split.next().map(str::trim).filter(|value| !value.is_empty());
    Some(match suffix {
        Some(suffix) => readable_markdown_text(&format!("{prefix} {number} {suffix}")),
        None => format!("{prefix} {number}"),
    })
}

/// Implements the is scene break operation for Outline navigation.
fn is_scene_break(line: &str) -> bool {
    if line.len() < 3 {
        return false;
    }
    let mut chars = line.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    matches!(first, '-' | '*' | '#') && chars.all(|character| character == first)
}

/// Implements the line break len operation for Outline navigation.
fn line_break_len(content: &str, position: usize, line_len: usize) -> usize {
    if position + line_len < content.len() {
        1
    } else {
        0
    }
}
