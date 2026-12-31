// Implements AI harness behavior for Response parser. Model output is parsed, repaired,
// traced, or staged so author content is never silently overwritten.
use crate::models::structured_response::StructuredResponse;

/// Implements the parse structured response operation for Response parser.
pub fn parse_structured_response(raw: &str) -> Result<StructuredResponse, String> {
    let trimmed = raw.trim();
    let unfenced = strip_markdown_fence(trimmed);
    let repaired_unfenced = escape_raw_control_characters_in_json_strings(&unfenced);
    serde_json::from_str(trimmed)
        .or_else(|_| serde_json::from_str(&unfenced))
        .or_else(|_| serde_json::from_str(&repaired_unfenced))
        .or_else(|_| {
            extract_json_object(trimmed).and_then(|json| {
                serde_json::from_str(json).or_else(|_| {
                    let repaired = escape_raw_control_characters_in_json_strings(json);
                    serde_json::from_str(&repaired)
                })
            })
        })
        .map_err(|err| err.to_string())
}

/// Implements the strip markdown fence operation for Response parser.
fn strip_markdown_fence(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.starts_with("```") {
        return trimmed.to_string();
    }

    let mut lines = trimmed.lines();
    lines.next();
    let mut body = lines.collect::<Vec<_>>().join("\n");
    if let Some(stripped) = body.strip_suffix("```") {
        body = stripped.trim_end().to_string();
    }
    body
}

/// Implements the extract json object operation for Response parser.
fn extract_json_object(raw: &str) -> Result<&str, serde_json::Error> {
    let start = raw.find('{').unwrap_or(0);
    let end = raw.rfind('}').map(|index| index + 1).unwrap_or(raw.len());
    // A model can emit the closing brace first. Keep that invalid reply on the normal
    // parse-error path instead of slicing with inverted byte offsets.
    let candidate = raw.get(start..end).unwrap_or(raw);
    serde_json::from_str::<serde_json::Value>(candidate).map(|_| candidate)
}

/// A reversed pair, including non-ASCII noise between the delimiters, must not panic.
#[test]
fn reversed_json_delimiters_return_a_parse_error() {
    assert!(parse_structured_response("} unfinished 🌙 {").is_err());
}

/// Implements the escape raw control characters in json strings operation for Response parser.
fn escape_raw_control_characters_in_json_strings(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len());
    let mut inside_string = false;
    let mut previous_was_escape = false;

    for character in raw.chars() {
        if inside_string {
            if previous_was_escape {
                escaped.push(character);
                previous_was_escape = false;
                continue;
            }

            match character {
                '\\' => {
                    escaped.push(character);
                    previous_was_escape = true;
                }
                '"' => {
                    escaped.push(character);
                    inside_string = false;
                }
                '\n' => escaped.push_str("\\n"),
                '\r' => escaped.push_str("\\r"),
                '\t' => escaped.push_str("\\t"),
                character if character.is_control() => {
                    escaped.push_str(&format!("\\u{:04x}", character as u32));
                }
                character => escaped.push(character),
            }
            continue;
        }

        if character == '"' {
            inside_string = true;
        }
        escaped.push(character);
    }

    escaped
}
