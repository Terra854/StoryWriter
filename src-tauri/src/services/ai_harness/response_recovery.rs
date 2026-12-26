// Implements AI harness behavior for Response recovery. Model output is parsed, repaired,
// traced, or staged so author content is never silently overwritten.
use serde_json::{json, Map, Value};

use crate::models::ai_harness_structured_responses::{
    ResponseRecoveryTrace, StructuredResponseInterpretRequest, StructuredResponseInterpretResult,
};
use crate::models::structured_response::StructuredResponse;

use super::response_parser::parse_structured_response;
use super::structured_responses::contract_for_workflow;

/// Implements the interpret structured response operation for Response recovery.
pub fn interpret_structured_response(
    request: StructuredResponseInterpretRequest,
) -> Result<StructuredResponseInterpretResult, String> {
    let workflow = request.workflow.trim();
    if workflow.is_empty() {
        return Err("Workflow is required before interpreting a structured response.".to_string());
    }

    let contract = contract_for_workflow(workflow)?;
    let raw = request.raw_response.trim();
    if raw.is_empty() {
        let note = "Model response was empty.".to_string();
        return Ok(StructuredResponseInterpretResult {
            response: safe_failure_response(workflow, &note),
            contract,
            recovered: true,
            recovery_notes: vec![note],
            raw_response_preserved: true,
            safe_failure: true,
        });
    }

    match parse_structured_response(raw) {
        Ok(response) if response.workflow == workflow => {
            return Ok(StructuredResponseInterpretResult {
                response,
                contract,
                recovered: false,
                recovery_notes: Vec::new(),
                raw_response_preserved: true,
                safe_failure: false,
            });
        }
        Ok(response) => {
            let note =
                format!("Expected workflow {workflow} but model returned {}.", response.workflow);
            return Ok(StructuredResponseInterpretResult {
                response: safe_failure_response(workflow, &note),
                contract,
                recovered: true,
                recovery_notes: vec![note],
                raw_response_preserved: true,
                safe_failure: true,
            });
        }
        Err(error) => {
            let mut notes = vec![format!("Initial structured parse failed: {error}")];
            if let Some(value) = recover_json_value(raw) {
                return Ok(recover_from_value(workflow, contract, value, notes));
            }

            notes.push("Recovered plain text as user-visible assistant text.".to_string());
            Ok(StructuredResponseInterpretResult {
                response: StructuredResponse {
                    workflow: workflow.to_string(),
                    status: "success".to_string(),
                    user_visible_text: raw.to_string(),
                    proposed_actions: Vec::new(),
                    metadata: json!({ "summary": "Recovered from plain text model response" }),
                    warnings: vec![
                        "Model returned plain text instead of the structured response envelope."
                            .to_string(),
                    ],
                    errors: Vec::new(),
                },
                contract,
                recovered: true,
                recovery_notes: notes,
                raw_response_preserved: true,
                safe_failure: false,
            })
        }
    }
}

/// Implements the recover malformed response operation for Response recovery.
pub fn recover_malformed_response(
    request: StructuredResponseInterpretRequest,
) -> Result<StructuredResponseInterpretResult, String> {
    interpret_structured_response(request)
}

/// Persist operational counts only. Parser notes and response bodies can contain author text.
pub fn recovery_trace(
    raw_response: &str,
    interpretation: &StructuredResponseInterpretResult,
) -> ResponseRecoveryTrace {
    ResponseRecoveryTrace {
        workflow: interpretation.contract.workflow.clone(),
        recovered: interpretation.recovered,
        safe_failure: interpretation.safe_failure,
        note_count: interpretation.recovery_notes.len(),
        response_bytes: raw_response.len(),
    }
}

/// Implements the recover from value operation for Response recovery.
fn recover_from_value(
    workflow: &str,
    contract: crate::models::ai_harness_structured_responses::StructuredResponseContract,
    value: Value,
    mut notes: Vec<String>,
) -> StructuredResponseInterpretResult {
    let Some(object) = value.as_object() else {
        notes.push("Recovered JSON was not an object.".to_string());
        return StructuredResponseInterpretResult {
            response: safe_failure_response(workflow, "Model response JSON was not an object."),
            contract,
            recovered: true,
            recovery_notes: notes,
            raw_response_preserved: true,
            safe_failure: true,
        };
    };

    let mut workflow_warning = None;
    let inserted_workflow = if let Some(returned_workflow) =
        object.get("workflow").and_then(Value::as_str)
    {
        if returned_workflow != workflow {
            if workflow == "continuity_audit" && has_recoverable_continuity_shape(object) {
                let note = format!(
                        "Expected workflow {workflow} but model returned a recoverable continuity audit payload."
                    );
                notes.push(note);
                workflow_warning = Some(format!(
                        "Recovered continuity audit response with non-standard workflow field: {returned_workflow}."
                    ));
            } else {
                let note =
                    format!("Expected workflow {workflow} but model returned {returned_workflow}.");
                notes.push(note.clone());
                return StructuredResponseInterpretResult {
                    response: safe_failure_response(workflow, &note),
                    contract,
                    recovered: true,
                    recovery_notes: notes,
                    raw_response_preserved: true,
                    safe_failure: true,
                };
            }
        }
        false
    } else {
        notes.push("Inserted missing workflow field.".to_string());
        true
    };

    let mut warnings = string_array(object.get("warnings"));
    let (proposed_actions, recovered_actions) = proposed_actions_from_object(workflow, object);
    let inserted_proposed_actions =
        !object.contains_key("proposed_actions") && proposed_actions.is_empty();
    if recovered_actions {
        notes.push(
            "Recovered proposed_actions from a workflow-specific response shape.".to_string(),
        );
        warnings.push("Recovered proposed_actions from non-standard response fields.".to_string());
    }

    let user_visible_text = first_string(
        object,
        &["user_visible_text", "overview", "content", "message", "answer", "text"],
    );
    let user_visible_text = match user_visible_text {
        Some(user_visible_text) => user_visible_text,
        None if !proposed_actions.is_empty() => {
            notes.push("Inserted missing user-visible text for action-only response.".to_string());
            warnings.push("Inserted missing user_visible_text field.".to_string());
            if workflow == "continuity_audit" {
                "Continuity audit completed with recovered findings.".to_string()
            } else {
                "Requested additional context.".to_string()
            }
        }
        None if object_has_answer_payload(object) => {
            notes.push("Recovered answer-shaped JSON as user-visible text.".to_string());
            warnings.push("Recovered answer-shaped JSON without user_visible_text.".to_string());
            serde_json::to_string_pretty(&Value::Object(object.clone()))
                .unwrap_or_else(|_| value.to_string())
        }
        None => {
            notes.push("Model response did not include user-visible text.".to_string());
            return StructuredResponseInterpretResult {
                response: safe_failure_response(
                    workflow,
                    "Model response did not include user-visible text.",
                ),
                contract,
                recovered: true,
                recovery_notes: notes,
                raw_response_preserved: true,
                safe_failure: true,
            };
        }
    };

    if inserted_workflow {
        warnings.push("Inserted missing workflow field.".to_string());
    }
    if let Some(workflow_warning) = workflow_warning {
        warnings.push(workflow_warning);
    }
    let errors = string_array(object.get("errors"));
    if inserted_proposed_actions {
        warnings.push("Inserted empty proposed_actions array.".to_string());
    }
    if !object.contains_key("warnings") {
        warnings.push("Inserted missing warnings array.".to_string());
    }
    let metadata =
        object.get("metadata").filter(|metadata| metadata.is_object()).cloned().unwrap_or_else(
            || {
                json!({
                    "summary": "Recovered from incomplete structured response",
                    "recovered_object": Value::Object(object.clone())
                })
            },
        );
    let status = object.get("status").and_then(Value::as_str).unwrap_or("success").to_string();

    notes.push("Recovered incomplete structured response envelope.".to_string());
    StructuredResponseInterpretResult {
        response: StructuredResponse {
            workflow: workflow.to_string(),
            status,
            user_visible_text,
            proposed_actions,
            metadata,
            warnings,
            errors,
        },
        contract,
        recovered: true,
        recovery_notes: notes,
        raw_response_preserved: true,
        safe_failure: false,
    }
}

/// Implements the proposed actions from object operation for Response recovery.
fn proposed_actions_from_object(workflow: &str, object: &Map<String, Value>) -> (Vec<Value>, bool) {
    if let Some(actions) = object
        .get("proposed_actions")
        .and_then(Value::as_array)
        .filter(|actions| !actions.is_empty())
    {
        return (actions.clone(), false);
    }

    if let Some(actions) = selection_edit_actions_from_object(workflow, object) {
        return (actions, true);
    }

    if workflow == "continuity_audit" {
        if let Some(actions) = continuity_issue_actions_from_object(object) {
            return (actions, true);
        }
    }

    let actions =
        object.get("proposed_actions").and_then(Value::as_array).cloned().unwrap_or_default();
    (actions, false)
}

/// Implements the selection edit actions from object operation for Response recovery.
fn selection_edit_actions_from_object(
    workflow: &str,
    object: &Map<String, Value>,
) -> Option<Vec<Value>> {
    if !matches!(workflow, "rewrite" | "expand" | "condense") {
        return None;
    }

    if let Some(action) = object
        .get("stage_manuscript_text")
        .or_else(|| object.get("stageManuscriptText"))
        .and_then(selection_edit_action_from_value)
    {
        return Some(vec![action]);
    }

    first_string(
        object,
        &[
            "replacement_text",
            "replacementText",
            "revised_text",
            "revisedText",
            "manuscript_text",
            "manuscriptText",
        ],
    )
    .map(|replacement| {
        vec![json!({
            "action_type": "stage_manuscript_text",
            "replacement_text": replacement,
        })]
    })
}

/// Implements the selection edit action from value operation for Response recovery.
fn selection_edit_action_from_value(value: &Value) -> Option<Value> {
    if let Some(replacement) = value.as_str() {
        return Some(json!({
            "action_type": "stage_manuscript_text",
            "replacement_text": replacement,
        }));
    }

    let object = value.as_object()?;
    let mut action = object.clone();
    if !action.contains_key("action_type")
        && !action.contains_key("actionType")
        && !action.contains_key("type")
    {
        action
            .insert("action_type".to_string(), Value::String("stage_manuscript_text".to_string()));
    }
    Some(Value::Object(action))
}

/// Implements the continuity issue actions from object operation for Response recovery.
fn continuity_issue_actions_from_object(object: &Map<String, Value>) -> Option<Vec<Value>> {
    for key in [
        "issues",
        "findings",
        "audit_findings",
        "auditFindings",
        "continuity_audit",
        "continuityAudit",
        "continuity_issues",
        "continuityIssues",
        "audit",
        "results",
        "problems",
        "contradictions",
        "inconsistencies",
    ] {
        let Some(values) = object.get(key).and_then(Value::as_array) else {
            continue;
        };
        let actions =
            values.iter().filter_map(continuity_issue_action_from_value).collect::<Vec<_>>();
        if !actions.is_empty() {
            return Some(actions);
        }
    }

    for key in ["tool_calls", "toolCalls", "calls"] {
        let Some(values) = object.get(key).and_then(Value::as_array) else {
            continue;
        };
        let actions =
            values.iter().filter_map(continuity_issue_action_from_tool_call).collect::<Vec<_>>();
        if !actions.is_empty() {
            return Some(actions);
        }
    }

    object
        .get("function_call")
        .and_then(continuity_issue_action_from_tool_call)
        .map(|action| vec![action])
}

/// Implements the has recoverable continuity shape operation for Response recovery.
fn has_recoverable_continuity_shape(object: &Map<String, Value>) -> bool {
    continuity_issue_actions_from_object(object).is_some()
}

/// Implements the continuity issue action from value operation for Response recovery.
fn continuity_issue_action_from_value(value: &Value) -> Option<Value> {
    if let Some(object) = value.as_object() {
        if object.contains_key("create_continuity_issue")
            || object.contains_key("createContinuityIssue")
        {
            return Some(value.clone());
        }

        let mut action = object.clone();
        if !action.contains_key("action_type")
            && !action.contains_key("actionType")
            && !action.contains_key("type")
        {
            action.insert(
                "action_type".to_string(),
                Value::String("create_continuity_issue".to_string()),
            );
        }
        return Some(Value::Object(action));
    }

    value.as_str().map(|text| {
        json!({
            "action_type": "create_continuity_issue",
            "severity": "Warning",
            "message": text
        })
    })
}

/// Implements the continuity issue action from tool call operation for Response recovery.
fn continuity_issue_action_from_tool_call(value: &Value) -> Option<Value> {
    let object = value.as_object()?;
    let function = object
        .get("function")
        .and_then(Value::as_object)
        .or_else(|| object.get("function_call").and_then(Value::as_object));
    let name = function
        .and_then(|function| function.get("name").and_then(Value::as_str))
        .or_else(|| object.get("name").and_then(Value::as_str))
        .or_else(|| object.get("tool").and_then(Value::as_str))?;
    if !is_continuity_issue_action_name(name) {
        return None;
    }

    let arguments = function
        .and_then(|function| function.get("arguments").or_else(|| function.get("args")))
        .or_else(|| object.get("arguments").or_else(|| object.get("args")))?;
    let mut action = argument_object(arguments)?;
    action.insert("action_type".to_string(), Value::String("create_continuity_issue".to_string()));
    Some(Value::Object(action))
}

/// Implements the argument object operation for Response recovery.
fn argument_object(value: &Value) -> Option<Map<String, Value>> {
    if let Some(object) = value.as_object() {
        return Some(object.clone());
    }

    value
        .as_str()
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .and_then(|value| value.as_object().cloned())
}

/// Implements the is continuity issue action name operation for Response recovery.
fn is_continuity_issue_action_name(name: &str) -> bool {
    matches!(
        normalize_action_name(name).as_str(),
        "create_continuity_issue"
            | "continuity_issue"
            | "issue"
            | "finding"
            | "problem"
            | "contradiction"
            | "inconsistency"
    )
}

/// Implements the normalize action name operation for Response recovery.
fn normalize_action_name(name: &str) -> String {
    name.trim().to_lowercase().replace('-', "_").replace(' ', "_")
}

/// Implements the object has answer payload operation for Response recovery.
fn object_has_answer_payload(object: &Map<String, Value>) -> bool {
    object.keys().any(|key| {
        !matches!(
            key.as_str(),
            "workflow"
                | "status"
                | "user_visible_text"
                | "proposed_actions"
                | "metadata"
                | "warnings"
                | "errors"
        )
    })
}

/// Implements the recover json value operation for Response recovery.
fn recover_json_value(raw: &str) -> Option<Value> {
    serde_json::from_str(raw)
        .ok()
        .or_else(|| serde_json::from_str(&strip_markdown_fence(raw)).ok())
        .or_else(|| extract_json_object(raw).and_then(|json| serde_json::from_str(&json).ok()))
}

/// Implements the strip markdown fence operation for Response recovery.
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

/// Implements the extract json object operation for Response recovery.
fn extract_json_object(raw: &str) -> Option<String> {
    let start = raw.find('{')?;
    let end = raw.rfind('}')?;
    (end >= start).then(|| raw[start..=end].to_string())
}

/// Implements the first string operation for Response recovery.
fn first_string(object: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    keys.iter()
        .filter_map(|key| object.get(*key).and_then(Value::as_str))
        .map(str::trim)
        .find(|value| !value.is_empty())
        .map(ToString::to_string)
}

/// Implements the string array operation for Response recovery.
fn string_array(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

/// Implements the safe failure response operation for Response recovery.
fn safe_failure_response(workflow: &str, message: &str) -> StructuredResponse {
    StructuredResponse {
        workflow: workflow.to_string(),
        status: "error".to_string(),
        user_visible_text: message.to_string(),
        proposed_actions: Vec::new(),
        metadata: json!({
            "summary": "Safe model response failure",
            "requires_review": true
        }),
        warnings: Vec::new(),
        errors: vec![message.to_string()],
    }
}
