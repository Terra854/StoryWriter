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

/// Model replies tend to follow the concrete JSON example even when surrounding
/// prose asks for more. The example must show a source label and a second quote.
#[test]
fn audit_example_demonstrates_separate_manuscript_and_record_citations() {
    let pack = instruction_pack_for_workflow("continuity_audit").unwrap();
    let start = pack
        .system_prompt
        .find("{\n  \"workflow\"")
        .or_else(|| pack.system_prompt.find("{\r\n  \"workflow\""))
        .expect("audit example");
    let example = serde_json::Deserializer::from_str(&pack.system_prompt[start..])
        .into_iter::<serde_json::Value>()
        .next()
        .unwrap()
        .unwrap();
    let evidence = &example["proposed_actions"][0]["evidence"];
    assert!(evidence[0]["source_id"].is_null() && evidence[0]["quote"].is_string());
    assert!(evidence[1]["source_id"].is_string() && evidence[1]["quote"].is_string());
}

/// Both kinds of supplied context can answer a lookup. Keep the evidence step
/// before the missing-information fallback so a short answer may still use them.
#[test]
fn assistant_checks_supplied_evidence_before_abstaining() {
    let pack = instruction_pack_for_workflow("assistant_chat").unwrap();
    let prompt = pack.system_prompt.to_lowercase();
    assert!(prompt.contains("automatic and pinned excerpts"));
    let quote = prompt.find("quote that sentence").unwrap();
    let missing = prompt.find("answer is unknown").unwrap();
    assert!(quote < missing);
}
