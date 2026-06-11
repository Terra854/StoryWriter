// Exercises Calendar Configuration service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::timeline::ProjectCalendar;
use storytelling_ai_canvas_lib::models::world_store_calendar_configuration::UpdateCalendarConfigurationRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::calendar_configuration::{
    format_year_label, read_calendar, update_calendar_configuration,
};

/// Checks that calendar configuration service normalizes and persists labels.
#[test]
fn calendar_configuration_service_normalizes_and_persists_labels() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Calendar Service")
        .expect("create project");

    update_calendar_configuration(UpdateCalendarConfigurationRequest {
        project_path: project.path.clone(),
        calendar: ProjectCalendar {
            era_name: "  ".to_string(),
            year_prefix: "AE ".to_string(),
            year_suffix: " Era ".to_string(),
            present_year: -12,
            month_names: vec![" First ".to_string(), " ".to_string()],
            days_per_year: 0,
            display_format: "".to_string(),
        },
    })
    .expect("save calendar");

    let loaded = read_calendar(&project.path).expect("read calendar");
    assert_eq!(loaded.era_name, "Common Era");
    assert_eq!(loaded.year_prefix, "AE");
    assert_eq!(loaded.year_suffix, "Era");
    assert_eq!(loaded.days_per_year, 365);
    assert_eq!(loaded.month_names, vec!["First"]);
    assert_eq!(format_year_label(-12, &loaded), "AE -12 Era");
}
