// Implements backend service logic for Basics. Service modules own business rules so command
// handlers remain small and predictable.
use crate::models::accessibility::{AccessibilityBasicsResponse, AccessibilityCheck};

/// Implements the accessibility basics status operation for Basics.
pub fn accessibility_basics_status() -> AccessibilityBasicsResponse {
    let checks = vec![
        check(
            "create-dialogs",
            "create",
            "Create dialogs expose names, labels, and keyboard focus.",
            "pass",
            None,
        ),
        check(
            "open-actions",
            "open",
            "Open-project and recent-project actions are reachable from buttons and the command palette.",
            "pass",
            None,
        ),
        check(
            "editor-label",
            "edit",
            "The manuscript editor exposes an accessible editing label.",
            "pass",
            None,
        ),
        check(
            "save-status",
            "save",
            "Save state is announced through status text and visible state colors.",
            "pass",
            None,
        ),
        check(
            "search-panel",
            "search",
            "Project search exposes a labeled search input and keyboard-reachable results.",
            "pass",
            None,
        ),
        check(
            "settings-dialog",
            "settings",
            "Settings are available without a project and can be operated with labeled controls.",
            "pass",
            None,
        ),
    ];

    let pass_count = checks.iter().filter(|check| check.status == "pass").count();
    let warning_count = checks.iter().filter(|check| check.status == "warning").count();
    let fail_count = checks.iter().filter(|check| check.status == "fail").count();

    AccessibilityBasicsResponse {
        checks,
        pass_count,
        warning_count,
        fail_count,
        ready: fail_count == 0,
    }
}

/// Implements the check operation for Basics.
fn check(
    id: &str,
    workflow: &str,
    label: &str,
    status: &str,
    recovery: Option<&str>,
) -> AccessibilityCheck {
    AccessibilityCheck {
        id: id.to_string(),
        workflow: workflow.to_string(),
        label: label.to_string(),
        status: status.to_string(),
        recovery: recovery.map(str::to_string),
    }
}
