// Locks the Tauri command contract for Calendar Configuration and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::world_store_calendar_configuration::{
    get_calendar_configuration, update_calendar_configuration,
};
use storytelling_ai_canvas_lib::models::timeline::ProjectCalendar;
use storytelling_ai_canvas_lib::models::world_store_calendar_configuration::{
    CalendarConfigurationRequest, UpdateCalendarConfigurationRequest,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that calendar configuration commands round trip project calendar.
#[test]
fn calendar_configuration_commands_round_trip_project_calendar() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Calendar Contract")
        .expect("create project");

    let saved = update_calendar_configuration(UpdateCalendarConfigurationRequest {
        project_path: project.path.clone(),
        calendar: ProjectCalendar {
            era_name: "Ash Reckoning".to_string(),
            year_prefix: "AR".to_string(),
            year_suffix: "After Ringfall".to_string(),
            present_year: 1247,
            month_names: vec!["Ember".to_string(), "Rain".to_string()],
            days_per_year: 400,
            display_format: "year".to_string(),
        },
    })
    .expect("save calendar");

    assert_eq!(saved.display_label, "AR 1247 After Ringfall");
    assert_eq!(saved.workspace.calendar.era_name, "Ash Reckoning");

    let loaded =
        get_calendar_configuration(CalendarConfigurationRequest { project_path: project.path })
            .expect("load calendar");

    assert_eq!(loaded.calendar.present_year, 1247);
    assert_eq!(loaded.calendar.month_names, vec!["Ember", "Rain"]);
}
