// Locks the Tauri command contract for Instruction Packs and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_instruction_packs::{
    get_instruction_pack, list_instruction_packs,
};
use storytelling_ai_canvas_lib::models::ai_harness_instruction_packs::InstructionPackRequest;

/// Checks that instruction pack commands report workflow specific templates.
#[test]
fn instruction_pack_commands_report_workflow_specific_templates() {
    let result = list_instruction_packs();

    assert!(result.templates.iter().any(|template| template.workflow == "continue"));
    assert!(result.templates.iter().any(|template| template.workflow == "continuity_audit"));

    let assistant =
        get_instruction_pack(InstructionPackRequest { workflow: "assistant_chat".to_string() })
            .expect("assistant pack");

    assert_eq!(assistant.template.id, "assistant-chat-v1");
    assert_eq!(assistant.response_contract.id, "assistant-chat-response-v1");
    assert!(assistant.system_prompt.contains("Do not summarize or repeat"));
}
