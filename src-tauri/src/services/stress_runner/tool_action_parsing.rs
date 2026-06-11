// Implements stress-harness behavior for Tool action parsing. Runs write explicit artifacts
// and keep generated projects separate from normal author workflows.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::models::ai_harness_structured_responses::StructuredResponseInterpretRequest;
use crate::models::stress_runner_tool_action_parsing::{
    ParsedToolAction, ToolActionParseRequest, ToolActionParseResult, ToolActionParsingReport,
    ToolActionParsingReportRequest, ToolActionParsingValidationIssue,
};
use crate::services::ai_harness::response_recovery::interpret_structured_response;
use crate::services::ai_harness::structured_responses::structured_response_contracts;

/// Implements the parse tool actions operation for Tool action parsing.
pub fn parse_tool_actions(
    request: ToolActionParseRequest,
) -> Result<ToolActionParseResult, String> {
    let interpretation = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: request.workflow.clone(),
        raw_response: request.raw_response.clone(),
    })?;
    let mut raw_actions = interpretation.response.proposed_actions.clone();
    if raw_actions.is_empty() {
        raw_actions = raw_actions_from_response_text(&request.raw_response);
    }

    let allowed_action_types = interpretation
        .contract
        .proposed_action_types
        .iter()
        .map(|action| normalize_action_name(action))
        .collect::<BTreeSet<_>>();
    let actions = raw_actions
        .iter()
        .enumerate()
        .map(|(index, action)| {
            parse_single_tool_action(
                index,
                action,
                &allowed_action_types,
                request.include_raw_actions,
            )
        })
        .collect::<Vec<_>>();

    let valid_action_count = actions.iter().filter(|action| action.status == "valid").count();
    let invalid_action_count = actions.iter().filter(|action| action.status == "invalid").count();
    let unsupported_action_count =
        actions.iter().filter(|action| action.status == "unsupported").count();
    let mut warnings = interpretation.response.warnings.clone();
    warnings.extend(actions.iter().flat_map(|action| action.warnings.clone()).collect::<Vec<_>>());
    let mut errors = interpretation.response.errors.clone();
    errors.extend(actions.iter().flat_map(|action| action.errors.clone()).collect::<Vec<_>>());

    Ok(ToolActionParseResult {
        workflow: interpretation.response.workflow,
        contract_id: interpretation.contract.id,
        status: if interpretation.safe_failure {
            "safe_failure".to_string()
        } else if unsupported_action_count > 0 || invalid_action_count > 0 {
            "needs_review".to_string()
        } else {
            "ready".to_string()
        },
        user_visible_text: interpretation.response.user_visible_text,
        recovered: interpretation.recovered,
        safe_failure: interpretation.safe_failure,
        action_count: actions.len(),
        valid_action_count,
        invalid_action_count,
        unsupported_action_count,
        actions,
        warnings,
        recovery_notes: interpretation.recovery_notes,
        errors,
    })
}

/// Implements the export tool action parsing report operation for Tool action parsing.
pub fn export_tool_action_parsing_report(
    request: ToolActionParsingReportRequest,
) -> Result<ToolActionParsingReport, String> {
    let parsed_samples = if request.include_samples {
        sample_requests().into_iter().map(parse_tool_actions).collect::<Result<Vec<_>, _>>()?
    } else {
        Vec::new()
    };
    let validation_issues = validate_tool_action_parsing_samples(&parsed_samples);
    let mut report = ToolActionParsingReport {
        status: if validation_issues.iter().any(|issue| issue.severity == "High") {
            "warning".to_string()
        } else {
            "ready".to_string()
        },
        sample_count: parsed_samples.len(),
        parsed_samples,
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

/// Implements the parse single tool action operation for Tool action parsing.
fn parse_single_tool_action(
    index: usize,
    action: &Value,
    allowed_action_types: &BTreeSet<String>,
    include_raw_action: bool,
) -> ParsedToolAction {
    let mut warnings = Vec::new();
    let mut errors = Vec::new();
    let (source_action_type, mut payload) = action_payload(action);
    let action_type = canonical_action_type(&source_action_type);

    if action_type.is_empty() {
        errors.push("Action does not declare an action type.".to_string());
    } else if source_action_type != action_type {
        warnings.push(format!("Normalized action type `{source_action_type}` to `{action_type}`."));
    }

    if let Some(object) = payload.as_object_mut() {
        object.insert("action_type".to_string(), Value::String(action_type.clone()));
    }

    let mut status = "valid".to_string();
    if action_type.is_empty() {
        status = "invalid".to_string();
    } else if !allowed_action_types.contains(&action_type) {
        status = "unsupported".to_string();
        errors
            .push(format!("Action type `{action_type}` is not allowed by this workflow contract."));
    } else {
        validate_payload_for_action(&action_type, &payload, &mut warnings, &mut errors);
        if !errors.is_empty() {
            status = "invalid".to_string();
        }
    }

    ParsedToolAction {
        index,
        action_type,
        source_action_type,
        status,
        review_required: action_requires_review(&payload),
        payload,
        raw_action: include_raw_action.then(|| action.clone()),
        warnings,
        errors,
    }
}

/// Implements the action payload operation for Tool action parsing.
fn action_payload(action: &Value) -> (String, Value) {
    let Some(object) = action.as_object() else {
        return (String::new(), json!({ "value": action }));
    };

    if let Some((name, payload)) = function_call_payload(object) {
        return (normalize_action_name(&name), payload);
    }

    if let Some(source_type) = action_type_field(object) {
        return (normalize_action_name(&source_type), Value::Object(object.clone()));
    }

    for (key, value) in object {
        let normalized = normalize_action_name(key);
        let canonical = canonical_action_type(&normalized);
        if !canonical.is_empty() {
            return (normalized, payload_from_wrapped_value(value));
        }
    }

    if object.len() == 1 {
        if let Some((key, value)) = object.iter().next() {
            return (normalize_action_name(key), payload_from_wrapped_value(value));
        }
    }

    (String::new(), Value::Object(object.clone()))
}

/// Implements the function call payload operation for Tool action parsing.
fn function_call_payload(object: &Map<String, Value>) -> Option<(String, Value)> {
    let function = object
        .get("function")
        .and_then(Value::as_object)
        .or_else(|| object.get("function_call").and_then(Value::as_object));
    let name = function
        .and_then(|function| function.get("name").and_then(Value::as_str))
        .or_else(|| object.get("name").and_then(Value::as_str))
        .or_else(|| object.get("tool").and_then(Value::as_str))?;
    let arguments = function
        .and_then(|function| function.get("arguments").or_else(|| function.get("args")))
        .or_else(|| object.get("arguments").or_else(|| object.get("args")));
    Some((
        name.to_string(),
        arguments
            .and_then(argument_object)
            .map(Value::Object)
            .unwrap_or_else(|| Value::Object(object.clone())),
    ))
}

/// Implements the action type field operation for Tool action parsing.
fn action_type_field(object: &Map<String, Value>) -> Option<String> {
    for field in ["action_type", "actionType", "type", "action", "name", "tool"] {
        if let Some(value) = object.get(field).and_then(Value::as_str) {
            return Some(value.to_string());
        }
    }

    object.get("function").and_then(Value::as_str).map(ToString::to_string)
}

/// Implements the payload from wrapped value operation for Tool action parsing.
fn payload_from_wrapped_value(value: &Value) -> Value {
    value
        .as_object()
        .map(|object| Value::Object(object.clone()))
        .unwrap_or_else(|| json!({ "value": value }))
}

/// Implements the argument object operation for Tool action parsing.
fn argument_object(value: &Value) -> Option<Map<String, Value>> {
    if let Some(object) = value.as_object() {
        return Some(object.clone());
    }

    value
        .as_str()
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .and_then(|value| value.as_object().cloned())
}

/// Implements the canonical action type operation for Tool action parsing.
fn canonical_action_type(action_type: &str) -> String {
    match normalize_action_name(action_type).as_str() {
        "request_context_document"
        | "request_context"
        | "load_context_documents"
        | "load_context" => "request_context_documents".to_string(),
        "stage_document_text"
        | "stage_world_entry_text"
        | "stage_text"
        | "replace_text"
        | "edit_text"
        | "rewrite_text" => "stage_manuscript_text".to_string(),
        "continuity_issue" | "issue" | "finding" | "create_issue" | "create_continuity_finding" => {
            "create_continuity_issue".to_string()
        }
        value => value.to_string(),
    }
}

/// Implements the validate payload for action operation for Tool action parsing.
fn validate_payload_for_action(
    action_type: &str,
    payload: &Value,
    warnings: &mut Vec<String>,
    errors: &mut Vec<String>,
) {
    match action_type {
        "request_context_documents" => {
            if !has_any_value(
                payload,
                &[
                    "document_ids",
                    "documentIds",
                    "document_paths",
                    "documentPaths",
                    "documents",
                    "ids",
                ],
            ) {
                errors.push(
                    "Context request action must include document ids, paths, or document descriptors."
                        .to_string(),
                );
            }
        }
        "stage_manuscript_text" => {
            if !has_any_value(
                payload,
                &["replacement_text", "replacementText", "new_text", "newText", "text", "content"],
            ) {
                errors.push("Stage text action must include replacement text.".to_string());
            }
            if !has_any_value(
                payload,
                &[
                    "original_text",
                    "originalText",
                    "target_range",
                    "targetRange",
                    "range",
                    "selection",
                ],
            ) {
                warnings.push(
                    "Stage text action does not include an explicit original text or target range."
                        .to_string(),
                );
            }
        }
        "create_continuity_issue" => {
            if !has_any_value(payload, &["message", "issue", "summary", "description"]) {
                errors.push(
                    "Continuity issue action must include a message or issue description."
                        .to_string(),
                );
            }
        }
        _ => {}
    }
}

/// Implements the has any value operation for Tool action parsing.
fn has_any_value(value: &Value, fields: &[&str]) -> bool {
    fields.iter().any(|field| {
        let Some(field_value) = value.get(*field) else {
            return false;
        };
        match field_value {
            Value::Null => false,
            Value::String(text) => !text.trim().is_empty(),
            Value::Array(values) => !values.is_empty(),
            Value::Object(object) => !object.is_empty(),
            _ => true,
        }
    })
}

/// Implements the action requires review operation for Tool action parsing.
fn action_requires_review(payload: &Value) -> bool {
    payload
        .get("action_type")
        .and_then(Value::as_str)
        .map(|action_type| action_type != "request_context_documents")
        .unwrap_or(true)
}

/// Implements the raw actions from response text operation for Tool action parsing.
fn raw_actions_from_response_text(raw_response: &str) -> Vec<Value> {
    let Some(value) = recover_json_value(raw_response) else {
        return Vec::new();
    };
    actions_from_value(&value)
}

/// Implements the actions from value operation for Tool action parsing.
fn actions_from_value(value: &Value) -> Vec<Value> {
    let Some(object) = value.as_object() else {
        return Vec::new();
    };

    for key in ["proposed_actions", "tool_calls", "toolCalls", "calls"] {
        if let Some(actions) = object.get(key).and_then(Value::as_array) {
            return actions.clone();
        }
    }

    object.get("function_call").map(|call| vec![call.clone()]).unwrap_or_default()
}

/// Implements the recover json value operation for Tool action parsing.
fn recover_json_value(raw: &str) -> Option<Value> {
    serde_json::from_str(raw)
        .ok()
        .or_else(|| serde_json::from_str(&strip_markdown_fence(raw)).ok())
        .or_else(|| extract_json_object(raw).and_then(|json| serde_json::from_str(&json).ok()))
}

/// Implements the strip markdown fence operation for Tool action parsing.
fn strip_markdown_fence(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.starts_with("```") {
        return trimmed.to_string();
    }

    let mut lines = trimmed.lines();
    lines.next();
    let mut body = lines.collect::<Vec<_>>().join("\n");
    if let Some(stripped) = body.strip_suffix("```") {
        body = stripped.trim_end().to_string();
    }
    body
}

/// Implements the extract json object operation for Tool action parsing.
fn extract_json_object(raw: &str) -> Option<String> {
    let start = raw.find('{')?;
    let end = raw.rfind('}')?;
    (end >= start).then(|| raw[start..=end].to_string())
}

/// Implements the normalize action name operation for Tool action parsing.
fn normalize_action_name(value: &str) -> String {
    let mut normalized = String::new();
    let mut previous_was_separator = false;
    for (index, ch) in value.trim().chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if index > 0 && !previous_was_separator {
                normalized.push('_');
            }
            normalized.push(ch.to_ascii_lowercase());
            previous_was_separator = false;
        } else if ch.is_ascii_alphanumeric() {
            normalized.push(ch.to_ascii_lowercase());
            previous_was_separator = false;
        } else if !previous_was_separator && !normalized.is_empty() {
            normalized.push('_');
            previous_was_separator = true;
        }
    }
    normalized.trim_matches('_').to_string()
}

/// Implements the validate tool action parsing samples operation for Tool action parsing.
fn validate_tool_action_parsing_samples(
    parsed_samples: &[ToolActionParseResult],
) -> Vec<ToolActionParsingValidationIssue> {
    let mut issues = Vec::new();
    let workflows_with_actions = parsed_samples
        .iter()
        .filter(|sample| sample.valid_action_count > 0)
        .map(|sample| sample.workflow.clone())
        .collect::<BTreeSet<_>>();
    for contract in structured_response_contracts()
        .into_iter()
        .filter(|contract| !contract.proposed_action_types.is_empty())
    {
        if !workflows_with_actions.contains(&contract.workflow) {
            issues.push(issue(
                "Warning",
                &contract.workflow,
                "No sample parsed a valid action for this action-bearing workflow.",
            ));
        }
    }

    for sample in parsed_samples {
        if sample.safe_failure {
            issues.push(issue(
                "High",
                &sample.workflow,
                "Sample response became a safe failure before actions could be parsed.",
            ));
        }
        if sample.action_count > 0
            && sample.valid_action_count == 0
            && sample.unsupported_action_count == 0
        {
            issues.push(issue(
                "High",
                &sample.workflow,
                "Sample response included actions but none parsed as valid.",
            ));
        }
    }
    issues
}

/// Implements the sample requests operation for Tool action parsing.
fn sample_requests() -> Vec<ToolActionParseRequest> {
    vec![
        sample_request(
            "assistant_chat",
            r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged a revision.","proposed_actions":[{"type":"stageDocumentText","original_text":"old","replacement_text":"new"}],"metadata":{},"warnings":[],"errors":[]}"#,
        ),
        sample_request(
            "assistant_chat",
            r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I need context first.","tool_calls":[{"function":{"name":"request_context_documents","arguments":"{\"document_ids\":[\"world-entry:yuzuki\"],\"reason\":\"Mentioned by the user.\"}"}}],"metadata":{},"warnings":[],"errors":[]}"#,
        ),
        sample_request(
            "continuity_audit",
            r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"One issue found.","proposed_actions":[{"create_continuity_issue":{"severity":"High","message":"The scene contradicts a loaded profile."}}],"metadata":{},"warnings":[],"errors":[]}"#,
        ),
        sample_request(
            "assistant_chat",
            r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I cannot delete the project.","proposed_actions":[{"action_type":"delete_project","project_id":"project-1"}],"metadata":{},"warnings":[],"errors":[]}"#,
        ),
    ]
}

/// Implements the sample request operation for Tool action parsing.
fn sample_request(workflow: &str, raw_response: &str) -> ToolActionParseRequest {
    ToolActionParseRequest {
        workflow: workflow.to_string(),
        raw_response: raw_response.to_string(),
        include_raw_actions: true,
    }
}

/// Implements the warnings for report request operation for Tool action parsing.
fn warnings_for_report_request(request: &ToolActionParsingReportRequest) -> Vec<String> {
    if request.include_samples {
        Vec::new()
    } else {
        vec![
            "Report omits sample model outputs; request include_samples to include action parsing checks."
                .to_string(),
        ]
    }
}

/// Implements the issue operation for Tool action parsing.
fn issue(severity: &str, workflow: &str, message: &str) -> ToolActionParsingValidationIssue {
    ToolActionParsingValidationIssue {
        severity: severity.to_string(),
        workflow: workflow.to_string(),
        message: message.to_string(),
    }
}

/// Implements the report path operation for Tool action parsing.
fn report_path(output_dir: &str) -> PathBuf {
    Path::new(output_dir).join("reports").join("tool-action-parsing.json")
}

/// Implements the write json file operation for Tool action parsing.
fn write_json_file(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the path string operation for Tool action parsing.
fn path_string(path: impl AsRef<Path>) -> String {
    path.as_ref().to_string_lossy().to_string()
}
