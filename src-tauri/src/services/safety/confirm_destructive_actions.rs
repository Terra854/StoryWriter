// Implements backend service logic for Confirm destructive actions. Service modules own
// business rules so command handlers remain small and predictable.
use crate::models::safety::{
    DestructiveActionConfirmationRequest, DestructiveActionConfirmationResponse,
};

/// Implements the destructive action confirmation operation for Confirm destructive actions.
pub fn destructive_action_confirmation(
    request: DestructiveActionConfirmationRequest,
) -> DestructiveActionConfirmationResponse {
    let label = if request.label.trim().is_empty() { "Untitled" } else { request.label.trim() };

    match request.action_type.as_str() {
        "deleteStory" => response(
            "Delete story?",
            if request.dirty {
                format!(
                    "Delete \"{label}\" and discard unsaved changes in its open chapters? This cannot be undone."
                )
            } else {
                format!("Delete \"{label}\" and all of its chapters? This cannot be undone.")
            },
            "Delete story",
        ),
        "deleteDocument" => {
            response(
                "Delete document?",
                if request.dirty {
                    format!("Delete \"{label}\" and discard its unsaved changes? This cannot be undone.")
                } else {
                    format!("Delete \"{label}\"? This cannot be undone.")
                },
                "Delete document",
            )
        }
        "deleteWorldEntry" => {
            response(
                "Delete world entry?",
                if request.dirty {
                    format!("Delete \"{label}\" and discard its unsaved changes? This cannot be undone.")
                } else {
                    format!("Delete \"{label}\"? This cannot be undone.")
                },
                "Delete entry",
            )
        }
        "deleteWorldCategory" if request.child_count > 0 => response(
            "Delete category?",
            format!(
                "Cannot delete \"{label}\" while {} {} it. Reassign or delete those entries first.",
                request.child_count,
                if request.child_count == 1 { "entry uses" } else { "entries use" }
            ),
            "Keep category",
        ),
        "deleteWorldCategory" => response(
            "Delete category?",
            format!(
                "Delete category \"{label}\"? This cannot be undone until categories are saved."
            ),
            "Delete category",
        ),
        "deleteModelProfile" => response(
            "Delete model profile?",
            format!("Delete model profile \"{label}\"? This cannot be undone."),
            "Delete profile",
        ),
        _ => response(
            "Delete revision?",
            format!("Delete revision \"{label}\"? This cannot be undone."),
            "Delete revision",
        ),
    }
}

/// Implements the response operation for Confirm destructive actions.
fn response(
    title: impl Into<String>,
    message: impl Into<String>,
    confirm_label: impl Into<String>,
) -> DestructiveActionConfirmationResponse {
    DestructiveActionConfirmationResponse {
        required: true,
        title: title.into(),
        message: message.into(),
        confirm_label: confirm_label.into(),
        cancel_label: "Cancel".to_string(),
    }
}
