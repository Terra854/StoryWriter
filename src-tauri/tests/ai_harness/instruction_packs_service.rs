// Exercises Instruction Packs service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::services::ai_harness::instruction_packs::{
    instruction_pack_for_workflow, list_instruction_packs,
};

/// Checks that instruction packs are distinct by workflow and contract.
#[test]
fn instruction_packs_are_distinct_by_workflow_and_contract() {
    let continue_pack = instruction_pack_for_workflow("continue").expect("continue pack");
    let rewrite_pack = instruction_pack_for_workflow("rewrite").expect("rewrite pack");

    assert_ne!(continue_pack.system_prompt, rewrite_pack.system_prompt);
    assert_eq!(continue_pack.template.expected_response_contract_id, "writing-suggestion-v1");
}

/// Checks that instruction pack list covers core ai workflows.
#[test]
fn instruction_pack_list_covers_core_ai_workflows() {
    let workflows = list_instruction_packs()
        .templates
        .into_iter()
        .map(|template| template.workflow)
        .collect::<Vec<_>>();

    for workflow in [
        "assistant_chat",
        "continue",
        "rewrite",
        "expand",
        "condense",
        "custom_prompt",
        "continuity_audit",
        "quality_evaluation",
        "stress_test",
    ] {
        assert!(workflows.contains(&workflow.to_string()), "{workflow} missing");
    }
}
