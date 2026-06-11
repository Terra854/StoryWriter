// Locks the Tauri command contract for Prompt Library Management and protects the payload shape
// consumed by the TypeScript frontend.
use std::path::Path;

use storytelling_ai_canvas_lib::cmd::stress_runner_prompt_library::{
    export_prompt_library_report, get_prompt_library_template, list_prompt_library_templates,
};
use storytelling_ai_canvas_lib::models::stress_runner_prompt_library::{
    PromptLibraryListRequest, PromptLibraryReportRequest, PromptLibraryTemplateRequest,
};

/// Checks that prompt library commands list get and export templates.
#[test]
fn prompt_library_commands_list_get_and_export_templates() {
    let list = list_prompt_library_templates(PromptLibraryListRequest {
        workflow: Some("quality_evaluation".to_string()),
        category: Some("evaluation".to_string()),
        include_body: false,
    });

    assert_eq!(list.templates.len(), 1);
    assert_eq!(list.templates[0].id, "quality-evaluation-v1");
    assert_eq!(list.templates[0].expected_response_contract_id, "quality-evaluation-response-v1");
    assert!(list.templates[0].body_preview.as_ref().is_some_and(|body| body.len() <= 180));

    let detail = get_prompt_library_template(PromptLibraryTemplateRequest {
        id: Some("quality-evaluation-v1".to_string()),
        workflow: None,
    })
    .expect("template detail");
    assert_eq!(detail.template.workflow, "quality_evaluation");
    assert_eq!(detail.response_contract.id, "quality-evaluation-response-v1");
    assert!(detail.system_prompt.contains("prose quality evaluator"));

    let output = tempfile::tempdir().expect("output dir");
    let report = export_prompt_library_report(PromptLibraryReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        include_body: false,
    })
    .expect("report");
    assert_eq!(report.status, "ready");
    assert!(report.template_count >= 9);
    assert!(report.categories.contains(&"writing".to_string()));
    assert!(report.categories.contains(&"evaluation".to_string()));
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
