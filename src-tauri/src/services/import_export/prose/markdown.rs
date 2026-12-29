//! Serialize approved runs without reinterpreting authored punctuation or reintroducing targets.
use super::Run;

/// Escape block markers only where they can start a new block. In particular, an escaped
/// "1." must not become a list and a literal entity must not decode on a second Markdown read.
pub(super) fn literal(text: &str) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        let mut leading = true;
        let mut digits = 0;
        for c in line.chars() {
            if matches!(c, '\\' | '[' | ']' | '*' | '_' | '`' | '<' | '>' | '#' | '~' | '&')
                || (leading && matches!(c, '-' | '+' | '='))
                || (digits > 0 && matches!(c, '.' | ')'))
            {
                out.push('\\');
            }
            if leading && c.is_ascii_digit() {
                digits += 1;
            } else if !c.is_whitespace() || digits > 0 {
                leading = false;
                digits = 0;
            }
            out.push(c);
        }
    }
    out
}

/// Delimit inline code with a longer backtick run than any appearing in the literal.
fn code_span(text: &str) -> String {
    let length = text.split(|c| c != '`').map(str::len).max().unwrap_or(0) + 1;
    let marker = "`".repeat(length);
    let pad = if text.starts_with('`')
        || text.ends_with('`')
        || (text.starts_with(' ') && text.ends_with(' ') && !text.trim().is_empty())
    {
        " "
    } else {
        ""
    };
    format!("{marker}{pad}{text}{pad}{marker}")
}

/// Keep outer styles open when a nested run changes. Closing and reopening every style
/// creates spurious delimiter runs around a nested word, changing its Markdown semantics.
pub(super) fn paragraph(out: &mut String, runs: &[Run]) {
    let mut open: Vec<&str> = Vec::with_capacity(3);
    for run in runs {
        let styles = [("**", run.bold), ("*", run.italic), ("~~", run.strike)];
        if let Some(at) = open.iter().position(|mark| !styles.contains(&(*mark, true))) {
            for mark in open.drain(at..).rev() {
                out.push_str(mark);
            }
        }
        for (mark, active) in styles {
            if active && !open.contains(&mark) {
                open.push(mark);
                out.push_str(mark);
            }
        }
        if run.code {
            out.push_str(&code_span(&run.text));
        } else if run.hard_break {
            out.push_str("\\\n");
        } else {
            out.push_str(&literal(&run.text));
        }
    }
    for mark in open.into_iter().rev() {
        out.push_str(mark);
    }
}
