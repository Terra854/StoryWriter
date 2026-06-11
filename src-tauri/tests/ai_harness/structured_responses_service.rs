// Exercises Structured Responses service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::services::ai_harness::structured_responses::{
    contract_for_workflow, list_structured_response_contracts,
};

/// Checks that structured response contracts define required standard fields.
#[test]
fn structured_response_contracts_define_required_standard_fields() {
    let assistant = contract_for_workflow("assistant_chat").expect("assistant contract");

    for field in [
        "workflow",
        "status",
        "user_visible_text",
        "proposed_actions",
        "metadata",
        "warnings",
        "errors",
    ] {
        assert!(assistant.required_fields.contains(&field.to_string()), "{field} missing");
    }
}

/// Checks that structured response contracts separate workflow action types.
#[test]
fn structured_response_contracts_separate_workflow_action_types() {
    let contracts = list_structured_response_contracts().contracts;
    let rewrite =
        contracts.iter().find(|contract| contract.workflow == "rewrite").expect("rewrite");
    let audit =
        contracts.iter().find(|contract| contract.workflow == "continuity_audit").expect("audit");

    assert!(rewrite.proposed_action_types.contains(&"stage_manuscript_text".to_string()));
    assert!(audit.proposed_action_types.contains(&"create_continuity_issue".to_string()));
}
