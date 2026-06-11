// Implements stress-harness behavior for Model neutral output contracts. Runs write explicit
// artifacts and keep generated projects separate from normal author workflows.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::models::ai_harness_structured_responses::StructuredResponseInterpretRequest;
use crate::models::stress_runner_model_neutral_output_contracts::{
    ModelNeutralOutputContractDetail, ModelNeutralOutputContractListRequest,
    ModelNeutralOutputContractListResult, ModelNeutralOutputContractReport,
    ModelNeutralOutputContractReportRequest, ModelNeutralOutputContractRequest,
    ModelNeutralOutputContractSummary, ModelNeutralOutputContractValidationIssue,
    ModelNeutralOutputExample, ModelNeutralOutputInterpretation,
};
use crate::services::ai_harness::instruction_packs::instruction_templates;
use crate::services::ai_harness::response_recovery::interpret_structured_response;
use crate::services::ai_harness::structured_responses::structured_response_contracts;
use serde::Serialize;

/// Defines the STANDARD REQUIRED FIELDS constant used by Model neutral output contracts.
const STANDARD_REQUIRED_FIELDS: &[&str] = &[
    "workflow",
    "status",
    "user_visible_text",
    "proposed_actions",
    "metadata",
    "warnings",
    "errors",
];

/// Implements the list model neutral output contracts operation for Model neutral output
/// contracts.
pub fn list_model_neutral_output_contracts(
    request: ModelNeutralOutputContractListRequest,
) -> ModelNeutralOutputContractListResult {
    let workflow_filter = normalize_filter(request.workflow.as_deref());
    let templates_by_workflow = prompt_templates_by_workflow();
    let contracts = structured_response_contracts()
        .into_iter()
        .filter(|contract| {
            workflow_filter.as_ref().is_none_or(|workflow| contract.workflow == *workflow)
        })
        .map(|contract| {
            summary_from_contract(contract.into(), &templates_by_workflow, request.include_examples)
        })
        .collect();
    ModelNeutralOutputContractListResult { contracts }
}

/// Implements the get model neutral output contract operation for Model neutral output
/// contracts.
pub fn get_model_neutral_output_contract(
    request: ModelNeutralOutputContractRequest,
) -> Result<ModelNeutralOutputContractDetail, String> {
    let templates_by_workflow = prompt_templates_by_workflow();
    let contract = if let Some(id) = normalize_filter(request.id.as_deref()) {
        structured_response_contracts().into_iter().find(|contract| contract.id == id).ok_or_else(
            || format!("No model-neutral output contract is registered with id {id}."),
        )?
    } else if let Some(workflow) = normalize_filter(request.workflow.as_deref()) {
        structured_response_contracts()
            .into_iter()
            .find(|contract| contract.workflow == workflow)
            .ok_or_else(|| {
            format!("No model-neutral output contract is registered for workflow {workflow}.")
        })?
    } else {
        return Err("Model-neutral output contract lookup requires an id or workflow.".to_string());
    };

    let summary = summary_from_contract(contract.into(), &templates_by_workflow, true);
    let interpretations = interpretations_for_examples(&summary.examples)?;
    Ok(ModelNeutralOutputContractDetail { contract: summary, interpretations })
}

/// Implements the export model neutral output contract report operation for Model neutral
/// output contracts.
pub fn export_model_neutral_output_contract_report(
    request: ModelNeutralOutputContractReportRequest,
) -> Result<ModelNeutralOutputContractReport, String> {
    let contracts = list_model_neutral_output_contracts(ModelNeutralOutputContractListRequest {
        workflow: None,
        include_examples: request.include_examples,
    })
    .contracts;
    let workflow_count =
        contracts.iter().map(|contract| contract.workflow.clone()).collect::<BTreeSet<_>>().len();
    let interpretations = if request.include_examples {
        interpretations_for_examples(
            &contracts.iter().flat_map(|contract| contract.examples.clone()).collect::<Vec<_>>(),
        )?
    } else {
        Vec::new()
    };
    let validation_issues = validate_model_neutral_output_contracts();
    let mut report = ModelNeutralOutputContractReport {
        status: if validation_issues.iter().any(|issue| issue.severity == "High") {
            "warning".to_string()
        } else {
            "ready".to_string()
        },
        contract_count: contracts.len(),
        workflow_count,
        contracts,
        interpretations,
        validation_issues,
        report_path: None,
        warnings: warnings_for_report_request(&request),
    };

    if !request.output_dir.trim().is_empty() {
        let path = report_path(&request.output_dir);
        write_json_file(&path, &report)?;
        report.report_path = Some(path_string(path));
        if let Some(path) = report.report_path.clone() {
            write_json_file(path, &report)?;
        }
    }

    Ok(report)
}

/// Implements the validate model neutral output contracts operation for Model neutral output
/// contracts.
pub fn validate_model_neutral_output_contracts() -> Vec<ModelNeutralOutputContractValidationIssue> {
    let mut issues = Vec::new();
    let contracts = structured_response_contracts();
    let mut ids = BTreeSet::new();
    let mut workflows = BTreeSet::new();
    let contracts_by_id = contracts
        .iter()
        .map(|contract| (contract.id.clone(), contract.workflow.clone()))
        .collect::<BTreeMap<_, _>>();

    for contract in &contracts {
        if contract.id.trim().is_empty() {
            issues.push(issue("High", &contract.workflow, "Contract id is required."));
        }
        if !ids.insert(contract.id.clone()) {
            issues.push(issue("High", &contract.workflow, "Contract id must be unique."));
        }
        if contract.workflow.trim().is_empty() {
            issues.push(issue("High", &contract.workflow, "Workflow is required."));
        }
        if !workflows.insert(contract.workflow.clone()) {
            issues.push(issue("High", &contract.workflow, "Workflow must be unique."));
        }
        for field in STANDARD_REQUIRED_FIELDS {
            if !contract.required_fields.contains(&field.to_string()) {
                issues.push(issue(
                    "High",
                    &contract.workflow,
                    &format!("Required field `{field}` is missing."),
                ));
            }
        }
        if contract.recovery_strategy.trim().is_empty() {
            issues.push(issue(
                "Warning",
                &contract.workflow,
                "Recovery strategy should explain how malformed output maps to app state.",
            ));
        }
        if response_modes_for_workflow(&contract.workflow).is_empty() {
            issues.push(issue(
                "Warning",
                &contract.workflow,
                "No response mode policy is registered for this workflow.",
            ));
        }
    }

    for pack in instruction_templates() {
        match contracts_by_id.get(&pack.template.expected_response_contract_id) {
            Some(workflow) if workflow == &pack.template.workflow => {}
            Some(workflow) => issues.push(issue(
                "High",
                &pack.template.workflow,
                &format!(
                    "Prompt template `{}` expects contract `{}` for workflow `{workflow}`.",
                    pack.template.id, pack.template.expected_response_contract_id
                ),
            )),
            None => issues.push(issue(
                "High",
                &pack.template.workflow,
                &format!(
                    "Prompt template `{}` expects unknown contract `{}`.",
                    pack.template.id, pack.template.expected_response_contract_id
                ),
            )),
        }
    }

    for example in sample_examples() {
        match interpret_example(&example) {
            Ok(interpretation) => {
                if interpretation.status != example.expected_status {
                    issues.push(issue(
                        "High",
                        &example.workflow,
                        &format!(
                            "Example `{}` mapped to status `{}` instead of `{}`.",
                            example.label, interpretation.status, example.expected_status
                        ),
                    ));
                }
                if interpretation.safe_failure != example.expected_safe_failure {
                    issues.push(issue(
                        "High",
                        &example.workflow,
                        &format!(
                            "Example `{}` safe-failure state did not match the expected app result.",
                            example.label
                        ),
                    ));
                }
            }
            Err(error) => issues.push(issue(
                "High",
                &example.workflow,
                &format!("Example `{}` could not be interpreted: {error}", example.label),
            )),
        }
    }

    issues
}

/// Implements the summary from contract operation for Model neutral output contracts.
fn summary_from_contract(
    mut contract: ModelNeutralOutputContractSummary,
    templates_by_workflow: &BTreeMap<String, Vec<String>>,
    include_examples: bool,
) -> ModelNeutralOutputContractSummary {
    contract.response_modes = response_modes_for_workflow(&contract.workflow);
    contract.prompt_template_ids =
        templates_by_workflow.get(&contract.workflow).cloned().unwrap_or_default();
    contract.examples = if include_examples {
        sample_examples()
            .into_iter()
            .filter(|example| example.workflow == contract.workflow)
            .collect()
    } else {
        Vec::new()
    };
    contract
}

/// Implements the prompt templates by workflow operation for Model neutral output contracts.
fn prompt_templates_by_workflow() -> BTreeMap<String, Vec<String>> {
    let mut templates = BTreeMap::new();
    for pack in instruction_templates() {
        templates.entry(pack.template.workflow).or_insert_with(Vec::new).push(pack.template.id);
    }
    templates
}

/// Implements the response modes for workflow operation for Model neutral output contracts.
fn response_modes_for_workflow(workflow: &str) -> Vec<String> {
    match workflow {
        "assistant_chat" => vec![
            "control_json".to_string(),
            "broad_document_markdown".to_string(),
            "decomposed_section_markdown".to_string(),
        ],
        "continue" | "rewrite" | "expand" | "condense" | "custom_prompt" => {
            vec!["control_json".to_string(), "replacement_text".to_string()]
        }
        "stress_test" => vec!["control_json".to_string(), "broad_document_markdown".to_string()],
        "assistant_rewrite_semantic_contract"
        | "continuity_audit"
        | "quality_evaluation"
        | "ai_change_attribution" => vec!["control_json".to_string()],
        _ => Vec::new(),
    }
}

/// Implements the interpretations for examples operation for Model neutral output contracts.
fn interpretations_for_examples(
    examples: &[ModelNeutralOutputExample],
) -> Result<Vec<ModelNeutralOutputInterpretation>, String> {
    examples.iter().map(interpret_example).collect()
}

/// Implements the interpret example operation for Model neutral output contracts.
fn interpret_example(
    example: &ModelNeutralOutputExample,
) -> Result<ModelNeutralOutputInterpretation, String> {
    let interpreted = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: example.workflow.clone(),
        raw_response: example.raw_response.clone(),
    })?;
    let metadata_keys = interpreted
        .response
        .metadata
        .as_object()
        .map(|object| object.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    Ok(ModelNeutralOutputInterpretation {
        label: example.label.clone(),
        workflow: interpreted.response.workflow.clone(),
        contract_id: interpreted.contract.id,
        status: interpreted.response.status,
        recovered: interpreted.recovered,
        safe_failure: interpreted.safe_failure,
        proposed_action_count: interpreted.response.proposed_actions.len(),
        metadata_keys,
        recovery_notes: interpreted.recovery_notes,
        user_visible_text: interpreted.response.user_visible_text,
    })
}

/// Implements the sample examples operation for Model neutral output contracts.
fn sample_examples() -> Vec<ModelNeutralOutputExample> {
    vec![
        example(
            "strict assistant json",
            "assistant_chat",
            r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I can help revise this chapter.","proposed_actions":[],"metadata":{"summary":"chat answer"},"warnings":[],"errors":[]}"#,
            "success",
            false,
        ),
        example(
            "markdown fenced assistant json",
            "assistant_chat",
            "```json\n{\"workflow\":\"assistant_chat\",\"status\":\"success\",\"user_visible_text\":\"I staged a revision for review.\",\"proposed_actions\":[{\"action_type\":\"stage_manuscript_text\",\"original_text\":\"old\",\"replacement_text\":\"new\"}],\"metadata\":{\"summary\":\"edit staged\"},\"warnings\":[],\"errors\":[]}\n```",
            "success",
            false,
        ),
        example(
            "continuity audit findings recovery",
            "continuity_audit",
            r#"{"workflow":"continuity_audit","status":"success","overview":"Audit found one issue.","findings":[{"severity":"High","issue":"The chapter contradicts the character profile.","suggestion":"Revise the scene to match the profile."}],"warnings":[],"errors":[]}"#,
            "success",
            false,
        ),
        example(
            "plain text assistant fallback",
            "assistant_chat",
            "The active document can be revised, but I need a narrower target.",
            "success",
            false,
        ),
    ]
}

/// Implements the example operation for Model neutral output contracts.
fn example(
    label: &str,
    workflow: &str,
    raw_response: &str,
    expected_status: &str,
    expected_safe_failure: bool,
) -> ModelNeutralOutputExample {
    ModelNeutralOutputExample {
        label: label.to_string(),
        workflow: workflow.to_string(),
        raw_response: raw_response.to_string(),
        expected_status: expected_status.to_string(),
        expected_safe_failure,
    }
}

/// Implements the normalize filter operation for Model neutral output contracts.
fn normalize_filter(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|value| !value.is_empty()).map(ToString::to_string)
}

/// Implements the warnings for report request operation for Model neutral output contracts.
fn warnings_for_report_request(request: &ModelNeutralOutputContractReportRequest) -> Vec<String> {
    if request.include_examples {
        Vec::new()
    } else {
        vec!["Report omits sample model outputs; request include_examples to include interpretation checks."
            .to_string()]
    }
}

/// Implements the issue operation for Model neutral output contracts.
fn issue(
    severity: &str,
    workflow: &str,
    message: &str,
) -> ModelNeutralOutputContractValidationIssue {
    ModelNeutralOutputContractValidationIssue {
        severity: severity.to_string(),
        workflow: workflow.to_string(),
        message: message.to_string(),
    }
}

/// Implements the report path operation for Model neutral output contracts.
fn report_path(output_dir: &str) -> PathBuf {
    Path::new(output_dir).join("reports").join("model-neutral-output-contracts.json")
}

/// Implements the write json file operation for Model neutral output contracts.
fn write_json_file(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the path string operation for Model neutral output contracts.
fn path_string(path: impl AsRef<Path>) -> String {
    path.as_ref().to_string_lossy().to_string()
}
