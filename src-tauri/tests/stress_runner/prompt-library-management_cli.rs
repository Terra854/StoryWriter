// Exercises the Prompt Library Management CLI entrypoint and its durable report output.
use std::path::Path;

use storytelling_ai_canvas_lib::harness_cli::prompt_library::export_prompt_library_report_cli;
use storytelling_ai_canvas_lib::models::stress_runner_prompt_library::PromptLibraryReportRequest;

/// Checks that cli entrypoint writes prompt library report.
#[test]
fn cli_entrypoint_writes_prompt_library_report() {
    let output = tempfile::tempdir().expect("output dir");
    let report = export_prompt_library_report_cli(PromptLibraryReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        include_body: false,
    })
    .expect("cli report");

    assert_eq!(report.status, "ready");
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
