// Exercises the Markdown Projection backend feature through its command contracts and service tests.
use storytelling_ai_canvas_lib::services::markdown_projection::{
    readable_markdown_snippet, readable_markdown_text,
};

/// Checks that markdown projection removes common authoring markers.
#[test]
fn markdown_projection_removes_common_authoring_markers() {
    let markdown = r#"
### Scene One

**Yuzuki** walked through *sunlight* with [Bell-Moon Theatre](world-entry:bell-moon).

> She did not burn.

- First beat
- Second beat

---
"#;

    let readable = readable_markdown_text(markdown);

    assert!(readable.contains("Scene One"));
    assert!(readable.contains("Yuzuki walked through sunlight with Bell-Moon Theatre."));
    assert!(readable.contains("She did not burn."));
    assert!(readable.contains("First beat Second beat"));
    assert!(readable.contains("Scene break"));
    assert!(!readable.contains("###"));
    assert!(!readable.contains("**"));
    assert!(!readable.contains("[Bell-Moon Theatre]"));
}

/// Checks that markdown projection tolerates partial markdown drafts.
#[test]
fn markdown_projection_tolerates_partial_markdown_drafts() {
    let readable = readable_markdown_snippet("### Partial **bold start and [open link");

    assert_eq!(readable, "Partial bold start and [open link");
}
