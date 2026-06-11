// Locks the Tauri command contract for Model Neutral Output Contracts and protects the payload
// shape consumed by the TypeScript frontend.
use std::path::Path;

use storytelling_ai_canvas_lib::cmd::stress_runner_model_neutral_output_contracts::{
    export_model_neutral_output_contract_report, get_model_neutral_output_contract,
    list_model_neutral_output_contracts,
};
use storytelling_ai_canvas_lib::models::stress_runner_model_neutral_output_contracts::{
    ModelNeutralOutputContractListRequest, ModelNeutralOutputContractReportRequest,
    ModelNeutralOutputContractRequest,
};

/// Checks that model neutral contract commands list get and export contracts.
#[test]
fn model_neutral_contract_commands_list_get_and_export_contracts() {
    let list = list_model_neutral_output_contracts(ModelNeutralOutputContractListRequest {
        workflow: Some("assistant_chat".to_string()),
        include_examples: true,
    });

    assert_eq!(list.contracts.len(), 1);
    assert_eq!(list.contracts[0].id, "assistant-chat-response-v1");
    assert!(list.contracts[0].response_modes.contains(&"control_json".to_string()));
    assert!(list.contracts[0].prompt_template_ids.contains(&"assistant-chat-v1".to_string()));
    assert!(list.contracts[0]
        .examples
        .iter()
        .any(|example| example.label == "markdown fenced assistant json"));

    let detail = get_model_neutral_output_contract(ModelNeutralOutputContractRequest {
        id: Some("assistant-chat-response-v1".to_string()),
        workflow: None,
    })
    .expect("contract detail");
    assert_eq!(detail.contract.workflow, "assistant_chat");
    assert!(detail
        .interpretations
        .iter()
        .any(|interpretation| interpretation.label == "plain text assistant fallback"
            && interpretation.recovered
            && !interpretation.safe_failure));

    let output = tempfile::tempdir().expect("output dir");
    let report =
        export_model_neutral_output_contract_report(ModelNeutralOutputContractReportRequest {
            output_dir: output.path().to_string_lossy().to_string(),
            include_examples: true,
        })
        .expect("report");
    assert_eq!(report.status, "ready");
    assert!(report.contract_count >= 9);
    assert!(report.validation_issues.is_empty());
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
