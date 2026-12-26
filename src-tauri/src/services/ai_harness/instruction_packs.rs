// Implements AI harness behavior for Instruction packs. Model output is parsed, repaired,
// traced, or staged so author content is never silently overwritten.
use crate::models::ai_harness_instruction_packs::{
    InstructionPackDetail, InstructionPackListResult, InstructionPackRequest,
};
use crate::models::instruction_template::InstructionTemplate;

use super::structured_responses::contract_for_workflow;

/// Defines the ASSISTANT CHAT PROMPT constant used by Instruction packs.
const ASSISTANT_CHAT_PROMPT: &str = include_str!("../../../prompts/writing/assistant-chat.md");
/// Defines the CONTINUE PROMPT constant used by Instruction packs.
const CONTINUE_PROMPT: &str = include_str!("../../../prompts/writing/continue-writing.md");
/// Defines the REWRITE PROMPT constant used by Instruction packs.
const REWRITE_PROMPT: &str = include_str!("../../../prompts/writing/rewrite-selection.md");
/// Defines the EXPAND PROMPT constant used by Instruction packs.
const EXPAND_PROMPT: &str = include_str!("../../../prompts/writing/expand-selection.md");
/// Defines the CONDENSE PROMPT constant used by Instruction packs.
const CONDENSE_PROMPT: &str = include_str!("../../../prompts/writing/condense-selection.md");
/// Defines the CUSTOM PROMPT constant used by Instruction packs.
const CUSTOM_PROMPT: &str = include_str!("../../../prompts/writing/custom-prompt.md");
/// Defines the CONTINUITY AUDIT PROMPT constant used by Instruction packs.
const CONTINUITY_AUDIT_PROMPT: &str = include_str!("../../../prompts/audit/continuity-audit.md");
/// Defines the QUALITY EVALUATION PROMPT constant used by Instruction packs.
const QUALITY_EVALUATION_PROMPT: &str =
    include_str!("../../../prompts/evaluation/quality-evaluation.md");
/// Defines the STRESS TEST PROMPT constant used by Instruction packs.
const STRESS_TEST_PROMPT: &str = include_str!("../../../prompts/stress/long-form-generation.md");

/// Implements the list instruction packs operation for Instruction packs.
pub fn list_instruction_packs() -> InstructionPackListResult {
    InstructionPackListResult {
        templates: instruction_templates().into_iter().map(|pack| pack.template).collect(),
    }
}

/// The operator's chapter template is shared by replay, live dispatch and the revision reader.
/// Keep test-only answers, withheld passages and scoring instructions outside this renderer.
pub fn chapter_prompt(
    chapter_number: usize,
    title: &str,
    target_words: usize,
    premise: &str,
) -> String {
    format!("Draft chapter {chapter_number}, {title}, in about {target_words} words. Premise: {premise}. Return only a JSON object with one nonempty text field.")
}

/// Implements the get instruction pack operation for Instruction packs.
pub fn get_instruction_pack(
    request: InstructionPackRequest,
) -> Result<InstructionPackDetail, String> {
    instruction_pack_for_workflow(&request.workflow)
}

/// Implements the instruction pack for workflow operation for Instruction packs.
pub fn instruction_pack_for_workflow(workflow: &str) -> Result<InstructionPackDetail, String> {
    built_in_instruction_packs()
        .into_iter()
        .find(|pack| pack.template.workflow == workflow)
        .ok_or_else(|| format!("No instruction pack is registered for {workflow}."))
}

/// Implements the system prompt for workflow operation for Instruction packs.
pub fn system_prompt_for_workflow(workflow: &str) -> Result<String, String> {
    instruction_pack_for_workflow(workflow).map(|pack| pack.system_prompt)
}

/// Implements the instruction templates operation for Instruction packs.
pub fn instruction_templates() -> Vec<InstructionPackDetail> {
    built_in_instruction_packs()
}

/// Implements the built in instruction packs operation for Instruction packs.
fn built_in_instruction_packs() -> Vec<InstructionPackDetail> {
    vec![
        pack(
            "assistant-chat-v1",
            "assistant_chat",
            "Assistant chat",
            "Answer targeted manuscript questions without rewriting unless asked.",
            "prompts/writing/assistant-chat.md",
            "assistant-chat-response-v1",
            ASSISTANT_CHAT_PROMPT,
            vec!["Do not echo the manuscript unless explicitly asked."],
        ),
        pack(
            "continue-writing-v1",
            "continue",
            "Continue writing",
            "Draft forward from the active cursor using manuscript voice and relevant context.",
            "prompts/writing/continue-writing.md",
            "writing-suggestion-v1",
            CONTINUE_PROMPT,
            vec!["Prioritize prose continuity and scene momentum."],
        ),
        pack(
            "rewrite-selection-v1",
            "rewrite",
            "Rewrite selection",
            "Propose a replacement for selected manuscript text while preserving intent.",
            "prompts/writing/rewrite-selection.md",
            "rewrite-suggestion-v1",
            REWRITE_PROMPT,
            vec!["Return staged replacement text, never silently overwrite."],
        ),
        pack(
            "expand-selection-v1",
            "expand",
            "Expand selection",
            "Add texture, clarity, or emotional beats to selected text.",
            "prompts/writing/expand-selection.md",
            "expand-suggestion-v1",
            EXPAND_PROMPT,
            vec!["Keep additions aligned with canon and scene purpose."],
        ),
        pack(
            "condense-selection-v1",
            "condense",
            "Condense selection",
            "Tighten selected text while preserving required meaning and voice.",
            "prompts/writing/condense-selection.md",
            "condense-suggestion-v1",
            CONDENSE_PROMPT,
            vec!["Preserve continuity details and remove repetition."],
        ),
        pack(
            "custom-prompt-v1",
            "custom_prompt",
            "Custom prompt",
            "Handle a user-specified writing request with explicit review boundaries.",
            "prompts/writing/custom-prompt.md",
            "custom-prompt-response-v1",
            CUSTOM_PROMPT,
            vec!["Treat project mutations as proposed actions only."],
        ),
        pack(
            "continuity-audit-v1",
            "continuity_audit",
            "Continuity audit",
            "Compare manuscript content against relevant worldbuilding context and report issues.",
            "prompts/audit/continuity-audit.md",
            "continuity-audit-response-v1",
            CONTINUITY_AUDIT_PROMPT,
            vec!["Report issues with evidence and suggested action."],
        ),
        pack(
            "quality-evaluation-v1",
            "quality_evaluation",
            "Quality evaluation",
            "Evaluate prose quality, continuity, pacing, and storytelling craft.",
            "prompts/evaluation/quality-evaluation.md",
            "quality-evaluation-response-v1",
            QUALITY_EVALUATION_PROMPT,
            vec!["Return rubric findings as metadata."],
        ),
        pack(
            "long-form-generation-v1",
            "stress_test",
            "Long-form generation",
            "Generate stress-test prose from scenario inputs for harness evaluation.",
            "prompts/stress/long-form-generation.md",
            "stress-test-response-v1",
            STRESS_TEST_PROMPT,
            vec!["Output must remain traceable for scenario comparison."],
        ),
    ]
}

/// Implements the pack operation for Instruction packs.
fn pack(
    id: &str,
    workflow: &str,
    title: &str,
    purpose: &str,
    template_path: &str,
    expected_response_contract_id: &str,
    system_prompt: &str,
    model_notes: Vec<&str>,
) -> InstructionPackDetail {
    InstructionPackDetail {
        template: InstructionTemplate {
            id: id.to_string(),
            workflow: workflow.to_string(),
            version: "1.0.0".to_string(),
            title: title.to_string(),
            purpose: purpose.to_string(),
            template_path: template_path.to_string(),
            expected_response_contract_id: expected_response_contract_id.to_string(),
            model_notes: model_notes.into_iter().map(ToString::to_string).collect(),
        },
        system_prompt: system_prompt.trim().to_string(),
        response_contract: contract_for_workflow(workflow)
            .expect("built-in instruction pack contract must exist"),
    }
}
