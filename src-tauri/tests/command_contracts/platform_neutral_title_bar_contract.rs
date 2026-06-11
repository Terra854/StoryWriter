// Locks the Tauri command contract for Platform Neutral Title Bar and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::models::app_shell_platform_neutral_title_bar::PlatformTitleBarStatus;

/// Checks that title bar status contract tracks neutral spacer.
#[test]
fn title_bar_status_contract_tracks_neutral_spacer() {
    let status =
        PlatformTitleBarStatus { uses_platform_neutral_spacer: true, decorative_traffic_lights: 0 };

    let serialized = serde_json::to_string(&status).expect("serialize");
    assert!(serialized.contains("uses_platform_neutral_spacer"));
    assert!(serialized.contains("\"decorative_traffic_lights\":0"));
}
