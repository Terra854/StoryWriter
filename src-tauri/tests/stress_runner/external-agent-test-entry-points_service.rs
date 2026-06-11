// Exercises External Agent Test Entry Points service behavior below the Tauri command layer.
use std::fs;
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_external_agent::{
    ExternalAgentChapterSeed, ExternalAgentFixture, ExternalAgentHarnessRequest,
    ExternalAgentScenario, ExternalAgentStorySeed, ExternalAgentWorldCategorySeed,
    ExternalAgentWorldEntrySeed,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle::read_workspace;
use storytelling_ai_canvas_lib::services::stress_runner::external_agent::run_external_agent_harness;

/// Builds a deterministic scenario fixture for harness and stress-runner tests.
fn scenario() -> ExternalAgentScenario {
    ExternalAgentScenario {
        id: "service-external-agent".to_string(),
        name: "Service External Agent".to_string(),
        project_name: "Service External Fixture".to_string(),
        fixture: ExternalAgentFixture {
            world_categories: vec![ExternalAgentWorldCategorySeed {
                name: "Character".to_string(),
                plural_name: Some("Characters".to_string()),
                icon_key: "person".to_string(),
                accent_color: "gold".to_string(),
            }],
            world_entries: vec![ExternalAgentWorldEntrySeed {
                category_name: "Character".to_string(),
                name: "Mara Fen".to_string(),
                status: "canon".to_string(),
                summary: "A courier who tests generated fixtures.".to_string(),
                notes: "# Mara Fen\n\nMara carries sealed letters through rain.".to_string(),
            }],
            stories: vec![ExternalAgentStorySeed {
                name: "Rain Letter".to_string(),
                kind: "novel".to_string(),
                status: "draft".to_string(),
                logline: "A courier crosses the city before the bridge closes.".to_string(),
                chapters: vec![
                    ExternalAgentChapterSeed {
                        title: "First Crossing".to_string(),
                        kind: "chapter".to_string(),
                        status: "draft".to_string(),
                        content: "# First Crossing\n\nMara reached the bridge at dawn.".to_string(),
                    },
                    ExternalAgentChapterSeed {
                        title: "Second Crossing".to_string(),
                        kind: "chapter".to_string(),
                        status: "draft".to_string(),
                        content: "# Second Crossing\n\nThe letter seal warmed in her palm."
                            .to_string(),
                    },
                ],
            }],
        },
        workflows: vec!["long_form_generation".to_string(), "collect_results".to_string()],
        long_form_scenario: None,
    }
}

/// Checks that service creates seeded project and collects workflow reports.
#[test]
fn service_creates_seeded_project_and_collects_workflow_reports() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_external_agent_harness(ExternalAgentHarnessRequest {
        scenario_path: None,
        scenario: Some(scenario()),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: String::new(),
        model_profile: None,
        resume: false,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("service result");

    assert_eq!(result.status, "completed");
    assert_eq!(result.created.category_ids.len(), 1);
    assert_eq!(result.created.entry_ids.len(), 1);
    assert_eq!(result.created.story_ids.len(), 1);
    assert_eq!(result.created.document_ids.len(), 2);
    assert!(result.workflow_results.iter().any(|workflow| {
        workflow.workflow == "collect_results" && workflow.summary.contains("world entries")
    }));

    let workspace = read_workspace(&result.project_path).expect("workspace");
    assert!(workspace.stories.iter().any(|story| story.name == "Rain Letter"));
    assert!(workspace.world_entries.iter().any(|entry| entry.name == "Mara Fen"));
    assert!(workspace.documents.iter().any(|document| document.title == "First Crossing"));
    assert!(workspace.documents.iter().any(|document| document.title == "Second Crossing"));

    let notes_path = Path::new(&result.project_path)
        .join("world")
        .join("entries")
        .join(format!("{}.md", result.created.entry_ids[0]));
    assert!(fs::read_to_string(notes_path).expect("notes").contains("Mara carries"));

    let trace = fs::read_to_string(&result.trace_path).expect("trace");
    assert!(trace.contains("\"step\":\"create_project\""));
    assert!(trace.contains("\"step\":\"seed_world_entry\""));
    assert!(trace.contains("\"step\":\"create_story\""));
    assert!(trace.contains("\"step\":\"invoke_workflow\""));

    let report = fs::read_to_string(&result.report_path).expect("report");
    assert!(report.contains("\"workflow_results\""));
}
