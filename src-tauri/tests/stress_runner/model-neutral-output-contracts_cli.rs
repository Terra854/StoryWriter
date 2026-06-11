// Exercises the Model Neutral Output Contracts CLI entrypoint and its durable report output.
use std::path::Path;

use storytelling_ai_canvas_lib::harness_cli::model_neutral_output_contracts::export_model_neutral_output_contract_report_cli;
use storytelling_ai_canvas_lib::models::stress_runner_model_neutral_output_contracts::ModelNeutralOutputContractReportRequest;

/// Checks that cli entrypoint writes model neutral contract report.
#[test]
fn cli_entrypoint_writes_model_neutral_contract_report() {
    let output = tempfile::tempdir().expect("output dir");
    let report =
        export_model_neutral_output_contract_report_cli(ModelNeutralOutputContractReportRequest {
            output_dir: output.path().to_string_lossy().to_string(),
            include_examples: false,
        })
        .expect("cli report");

    assert_eq!(report.status, "ready");
    assert!(report.contract_count >= 9);
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
