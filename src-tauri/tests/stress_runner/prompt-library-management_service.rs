// Exercises Prompt Library Management service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_prompt_library::{
    PromptLibraryListRequest, PromptLibraryReportRequest, PromptLibraryTemplateRequest,
};
use storytelling_ai_canvas_lib::services::stress_runner::prompt_library::{
    export_prompt_library_report, get_prompt_library_template, list_prompt_library_templates,
};

/// Checks that service filters templates by workflow and category.
#[test]
fn service_filters_templates_by_workflow_and_category() {
    let writing = list_prompt_library_templates(PromptLibraryListRequest {
        workflow: None,
        category: Some("writing".to_string()),
        include_body: false,
    });
    assert!(writing.templates.iter().any(|template| template.workflow == "assistant_chat"));
    assert!(writing.templates.iter().any(|template| template.workflow == "rewrite"));
    assert!(writing.templates.iter().all(|template| template.category == "writing"));

    let stress = list_prompt_library_templates(PromptLibraryListRequest {
        workflow: Some("stress_test".to_string()),
        category: None,
        include_body: true,
    });
    assert_eq!(stress.templates.len(), 1);
    assert_eq!(stress.templates[0].id, "long-form-generation-v1");
    assert!(stress.templates[0]
        .body_preview
        .as_ref()
        .is_some_and(|body| body.contains("long-form stress generation")));
}

/// Checks that service returns full template detail with contract.
#[test]
fn service_returns_full_template_detail_with_contract() {
    let detail = get_prompt_library_template(PromptLibraryTemplateRequest {
        id: None,
        workflow: Some("continuity_audit".to_string()),
    })
    .expect("continuity detail");

    assert_eq!(detail.template.id, "continuity-audit-v1");
    assert_eq!(detail.template.category, "audit");
    assert_eq!(detail.response_contract.workflow, "continuity_audit");
    assert!(detail
        .response_contract
        .proposed_action_types
        .contains(&"create_continuity_issue".to_string()));
}

/// Checks that service exports validation report for harnesses.
#[test]
fn service_exports_validation_report_for_harnesses() {
    let output = tempfile::tempdir().expect("output dir");
    let report = export_prompt_library_report(PromptLibraryReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        include_body: true,
    })
    .expect("report");

    assert_eq!(report.status, "ready");
    assert!(report.validation_issues.is_empty());
    assert!(report.templates.iter().any(|template| template.workflow == "quality_evaluation"));
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
