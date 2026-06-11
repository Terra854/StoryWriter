// Exercises Platform Neutral Title Bar service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::services::app_shell::title_bar::platform_title_bar_status;

/// Checks that title bar service reports no decorative traffic lights.
#[test]
fn title_bar_service_reports_no_decorative_traffic_lights() {
    let status = platform_title_bar_status();

    assert!(status.uses_platform_neutral_spacer);
    assert_eq!(status.decorative_traffic_lights, 0);
}
