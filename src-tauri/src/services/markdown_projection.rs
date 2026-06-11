// Implements backend service logic for Markdown projection. Service modules own business rules
// so command handlers remain small and predictable.
pub fn readable_markdown_text(markdown: &str) -> String {
    markdown
        .lines()
        .map(readable_markdown_line)
        .collect::<Vec<_>>()
        .join("\n")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Implements the readable markdown snippet operation for Markdown projection.
pub fn readable_markdown_snippet(markdown: &str) -> String {
    readable_markdown_text(markdown)
}

/// Implements the readable markdown line operation for Markdown projection.
fn readable_markdown_line(line: &str) -> String {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if is_scene_break(trimmed) {
        return "Scene break".to_string();
    }

    let without_heading = strip_heading_marker(trimmed);
    let without_quote = strip_quote_marker(without_heading);
    let without_list = strip_list_marker(without_quote);
    readable_inline_markdown(without_list)
}

/// Implements the strip heading marker operation for Markdown projection.
fn strip_heading_marker(line: &str) -> &str {
    let hash_count = line.chars().take_while(|character| *character == '#').count();
    if (1..=6).contains(&hash_count) && line.chars().nth(hash_count) == Some(' ') {
        line[hash_count + 1..].trim_start()
    } else {
        line
    }
}

/// Implements the strip quote marker operation for Markdown projection.
fn strip_quote_marker(line: &str) -> &str {
    line.strip_prefix('>').map(str::trim_start).unwrap_or(line)
}

/// Implements the strip list marker operation for Markdown projection.
fn strip_list_marker(line: &str) -> &str {
    let trimmed = line.trim_start();
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return rest.trim_start();
        }
    }

    let mut digits = 0;
    for character in trimmed.chars() {
        if character.is_ascii_digit() {
            digits += character.len_utf8();
        } else {
            break;
        }
    }
    if digits > 0 {
        let rest = &trimmed[digits..];
        if let Some(rest) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return rest.trim_start();
        }
    }

    line
}

/// Implements the readable inline markdown operation for Markdown projection.
fn readable_inline_markdown(line: &str) -> String {
    let mut output = String::with_capacity(line.len());
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0;

    while index < chars.len() {
        if chars[index] == '[' {
            if let Some((label, next_index)) = parse_markdown_link(&chars, index) {
                output.push_str(&label);
                index = next_index;
                continue;
            }
        }

        if chars[index] == '`' {
            index = skip_repeated_marker(&chars, index, '`');
            continue;
        }

        if chars[index] == '*' || chars[index] == '_' {
            index = skip_repeated_marker(&chars, index, chars[index]);
            continue;
        }

        output.push(chars[index]);
        index += 1;
    }

    output
}

/// Implements the parse markdown link operation for Markdown projection.
fn parse_markdown_link(chars: &[char], start: usize) -> Option<(String, usize)> {
    let close_bracket = chars[start + 1..]
        .iter()
        .position(|character| *character == ']')
        .map(|offset| start + 1 + offset)?;
    if chars.get(close_bracket + 1) != Some(&'(') {
        return None;
    }
    let close_paren = chars[close_bracket + 2..]
        .iter()
        .position(|character| *character == ')')
        .map(|offset| close_bracket + 2 + offset)?;
    let label = chars[start + 1..close_bracket].iter().collect();
    Some((label, close_paren + 1))
}

/// Implements the skip repeated marker operation for Markdown projection.
fn skip_repeated_marker(chars: &[char], start: usize, marker: char) -> usize {
    let mut index = start;
    while chars.get(index) == Some(&marker) {
        index += 1;
    }
    index
}

/// Implements the is scene break operation for Markdown projection.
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
