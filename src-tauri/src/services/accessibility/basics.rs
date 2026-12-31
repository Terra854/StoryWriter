//! Compatibility response for the original accessibility status command.
use crate::models::accessibility::AccessibilityBasicsResponse;

/// The desktop service cannot inspect the live DOM or the author's assistive technology.
/// Until there are measurements, return an explicitly unassessed result. The frontend
/// offers manual guidance independently of this command.
pub fn accessibility_basics_status() -> AccessibilityBasicsResponse {
    AccessibilityBasicsResponse {
        checks: Vec::new(),
        pass_count: 0,
        warning_count: 0,
        fail_count: 0,
        ready: false,
    }
}
