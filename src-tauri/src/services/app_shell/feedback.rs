// Implements backend service logic for Feedback. Service modules own business rules so command
// handlers remain small and predictable.
use crate::models::app_shell_feedback::{
    FeedbackEventRequest, FeedbackEventResponse, FeedbackToast,
};

/// Implements the feedback event status operation for Feedback.
pub fn feedback_event_status(request: FeedbackEventRequest) -> FeedbackEventResponse {
    let tone = normalize_tone(request.tone.as_deref());
    let message =
        normalize_message(&request.message).unwrap_or_else(|| fallback_message(&tone).to_string());
    let recovery = request
        .recovery
        .into_iter()
        .filter_map(|step| normalize_message(&step))
        .collect::<Vec<_>>();
    let ttl_ms = request.ttl_ms.unwrap_or_else(|| default_ttl_ms(&tone));
    let icon = request.icon.or_else(|| Some(default_icon(&tone).to_string()));

    FeedbackEventResponse {
        aria_live: if tone == "error" { "assertive" } else { "polite" }.to_string(),
        toast: FeedbackToast {
            id: format!("feedback-{}-{}", tone, message.len()),
            message,
            tone,
            icon,
            recovery,
            ttl_ms,
        },
    }
}

/// Implements the normalize message operation for Feedback.
fn normalize_message(message: &str) -> Option<String> {
    let normalized = message.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        None
    } else {
        Some(normalized)
    }
}

/// Implements the normalize tone operation for Feedback.
fn normalize_tone(tone: Option<&str>) -> String {
    match tone.unwrap_or("info").to_lowercase().as_str() {
        "success" => "success".to_string(),
        "warning" => "warning".to_string(),
        "error" => "error".to_string(),
        _ => "info".to_string(),
    }
}

/// Implements the default ttl ms operation for Feedback.
fn default_ttl_ms(tone: &str) -> u64 {
    match tone {
        "success" => 2400,
        "warning" => 4200,
        "error" => 6200,
        _ => 3000,
    }
}

/// Implements the default icon operation for Feedback.
fn default_icon(tone: &str) -> &'static str {
    match tone {
        "success" => "check",
        "error" => "x",
        _ => "info",
    }
}

/// Implements the fallback message operation for Feedback.
fn fallback_message(tone: &str) -> &'static str {
    match tone {
        "success" => "Done.",
        "warning" => "Action needs attention.",
        "error" => "Action failed.",
        _ => "Action unavailable.",
    }
}
