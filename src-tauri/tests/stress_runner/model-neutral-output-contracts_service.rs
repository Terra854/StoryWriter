// Exercises Model Neutral Output Contracts service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_model_neutral_output_contracts::{
    ModelNeutralOutputContractListRequest, ModelNeutralOutputContractReportRequest,
    ModelNeutralOutputContractRequest,
};
use storytelling_ai_canvas_lib::services::stress_runner::model_neutral_output_contracts::{
    export_model_neutral_output_contract_report, get_model_neutral_output_contract,
    list_model_neutral_output_contracts, validate_model_neutral_output_contracts,
};

/// Checks that service maps provider variants to the same app contract.
#[test]
fn service_maps_provider_variants_to_the_same_app_contract() {
    let detail = get_model_neutral_output_contract(ModelNeutralOutputContractRequest {
        id: None,
        workflow: Some("assistant_chat".to_string()),
    })
    .expect("assistant contract detail");

    assert_eq!(detail.contract.id, "assistant-chat-response-v1");
    assert!(detail.interpretations.len() >= 3);
    assert!(detail
        .interpretations
        .iter()
        .all(|interpretation| interpretation.workflow == "assistant_chat"));
    assert!(detail
        .interpretations
        .iter()
        .any(|interpretation| interpretation.proposed_action_count == 1));
}

/// Checks that service validates prompt templates against declared contracts.
#[test]
fn service_validates_prompt_templates_against_declared_contracts() {
    let issues = validate_model_neutral_output_contracts();

    assert!(issues.is_empty(), "{issues:#?}");

    let contracts = list_model_neutral_output_contracts(ModelNeutralOutputContractListRequest {
        workflow: None,
        include_examples: false,
    });
    let audit = contracts
        .contracts
        .iter()
        .find(|contract| contract.workflow == "continuity_audit")
        .expect("continuity contract");

    assert_eq!(audit.response_modes, vec!["control_json".to_string()]);
    assert!(audit.prompt_template_ids.contains(&"continuity-audit-v1".to_string()));
    assert!(audit.proposed_action_types.contains(&"create_continuity_issue".to_string()));
}

/// Checks that service exports contract report for external harnesses.
#[test]
fn service_exports_contract_report_for_external_harnesses() {
    let output = tempfile::tempdir().expect("output dir");
    let report =
        export_model_neutral_output_contract_report(ModelNeutralOutputContractReportRequest {
            output_dir: output.path().to_string_lossy().to_string(),
            include_examples: true,
        })
        .expect("report");

    assert_eq!(report.status, "ready");
    assert!(report.workflow_count >= 9);
    assert!(report
        .interpretations
        .iter()
        .any(|interpretation| interpretation.label == "plain text assistant fallback"
            && interpretation.recovered));
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
