// Implements AI harness behavior for Structured responses. Model output is parsed, repaired,
// traced, or staged so author content is never silently overwritten.
use crate::models::ai_harness_structured_responses::{
    StructuredResponseContract, StructuredResponseContractListResult,
};

/// Defines the STANDARD REQUIRED FIELDS constant used by Structured responses.
const STANDARD_REQUIRED_FIELDS: &[&str] = &[
    "workflow",
    "status",
    "user_visible_text",
    "proposed_actions",
    "metadata",
    "warnings",
    "errors",
];

/// Implements the list structured response contracts operation for Structured responses.
pub fn list_structured_response_contracts() -> StructuredResponseContractListResult {
    StructuredResponseContractListResult { contracts: structured_response_contracts() }
}

/// Implements the contract for workflow operation for Structured responses.
pub fn contract_for_workflow(workflow: &str) -> Result<StructuredResponseContract, String> {
    structured_response_contracts()
        .into_iter()
        .find(|contract| contract.workflow == workflow)
        .ok_or_else(|| format!("No structured response contract is registered for {workflow}."))
}

/// Implements the structured response contracts operation for Structured responses.
pub fn structured_response_contracts() -> Vec<StructuredResponseContract> {
    vec![
        contract(
            "assistant-chat-response-v1",
            "assistant_chat",
            "Assistant chat response",
            vec!["request_context_documents", "stage_manuscript_text"],
            "Extract JSON, repair missing envelope fields, or return a safe assistant error.",
        ),
        contract(
            "assistant-rewrite-semantic-contract-v1",
            "assistant_rewrite_semantic_contract",
            "Assistant semantic rewrite contract",
            vec![],
            "Extract JSON and preserve contract metadata for broad rewrite validation.",
        ),
        contract(
            "writing-suggestion-v1",
            "continue",
            "Writing continuation response",
            vec!["stage_manuscript_text"],
            "Extract JSON, preserve generated prose as staged text, or return a safe failure.",
        ),
        contract(
            "rewrite-suggestion-v1",
            "rewrite",
            "Rewrite response",
            vec!["stage_manuscript_text"],
            "Extract JSON, preserve replacement prose as staged text, or return a safe failure.",
        ),
        contract(
            "expand-suggestion-v1",
            "expand",
            "Expansion response",
            vec!["stage_manuscript_text"],
            "Extract JSON, preserve expanded prose as staged text, or return a safe failure.",
        ),
        contract(
            "condense-suggestion-v1",
            "condense",
            "Condensation response",
            vec!["stage_manuscript_text"],
            "Extract JSON, preserve condensed prose as staged text, or return a safe failure.",
        ),
        contract(
            "custom-prompt-response-v1",
            "custom_prompt",
            "Custom prompt response",
            vec!["stage_manuscript_text"],
            "Extract JSON and require review for any proposed manuscript action.",
        ),
        contract(
            "continuity-audit-response-v1",
            "continuity_audit",
            "Continuity audit response",
            vec!["request_context_documents", "create_continuity_issue"],
            "Extract JSON and keep every issue as a reviewable finding.",
        ),
        contract(
            "quality-evaluation-response-v1",
            "quality_evaluation",
            "Quality evaluation response",
            vec![],
            "Extract JSON and preserve findings as metadata.",
        ),
        contract(
            "ai-change-attribution-response-v1",
            "ai_change_attribution",
            "AI change attribution response",
            vec![],
            "Extract JSON and preserve source-count metadata.",
        ),
        contract(
            "stress-test-response-v1",
            "stress_test",
            "Stress test response",
            vec!["stage_manuscript_text"],
            "Extract JSON and preserve diagnostics for scenario comparison.",
        ),
    ]
}

/// Implements the contract operation for Structured responses.
fn contract(
    id: &str,
    workflow: &str,
    title: &str,
    proposed_action_types: Vec<&str>,
    recovery_strategy: &str,
) -> StructuredResponseContract {
    StructuredResponseContract {
        id: id.to_string(),
        workflow: workflow.to_string(),
        title: title.to_string(),
        required_fields: STANDARD_REQUIRED_FIELDS.iter().map(|field| field.to_string()).collect(),
        proposed_action_types: proposed_action_types.into_iter().map(ToString::to_string).collect(),
        recovery_strategy: recovery_strategy.to_string(),
    }
}
