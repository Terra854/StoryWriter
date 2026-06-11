// Defines serialized Rust models for App shell platform neutral title bar. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Platform Title Bar Status data across the App shell platform neutral title bar
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlatformTitleBarStatus {
    pub uses_platform_neutral_spacer: bool,
    pub decorative_traffic_lights: u8,
}
