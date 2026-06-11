// Validates Continuity Audit parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::services::continuity::continuity_audit::parse_continuity_audit_response;

/// Checks that continuity audit parser recovers context request from markdown fence.
#[test]
fn continuity_audit_parser_recovers_context_request_from_markdown_fence() {
    let parsed = parse_continuity_audit_response(
        r#"```json
{"workflow":"continuity_audit","status":"needs_context","user_visible_text":"Need the entry.","proposed_actions":[{"action_type":"request_context_documents","document_ids":["world-entry:entry_yuzuki"],"reason":"Check Yuzuki."}],"metadata":{},"warnings":[],"errors":[]}
```"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "continuity_audit");
    assert_eq!(parsed.status, "needs_context");
    assert_eq!(
        parsed.proposed_actions[0]["action_type"].as_str(),
        Some("request_context_documents")
    );
}

/// Checks that continuity audit parser extracts issue action from partial envelope.
#[test]
fn continuity_audit_parser_extracts_issue_action_from_partial_envelope() {
    let parsed = parse_continuity_audit_response(
        r#"{"status":"success","content":"Found one issue.","proposed_actions":[{"type":"create_continuity_issue","severity":"Warning","message":"The bridge contradicts the loaded entry."}]}"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "continuity_audit");
    assert_eq!(parsed.user_visible_text, "Found one issue.");
    assert_eq!(parsed.proposed_actions[0]["action_type"].as_str(), Some("create_continuity_issue"));
    assert!(parsed.proposed_actions[0].get("type").is_none());
    assert!(parsed.warnings.iter().any(|warning| warning.contains("workflow")));
}

/// Checks that continuity audit parser recovers llama tool call context request.
#[test]
fn continuity_audit_parser_recovers_llama_tool_call_context_request() {
    let parsed = parse_continuity_audit_response(
        r#"<|tool_call>call:request_context_documents{document_ids:[<|"|>world-entry:entry_aiko_takahashi<|"|>,<|"|>world-entry:entry_bell_moon_theatre<|"|>,<|"|>world-entry:entry_vampiric_ballerina<|"|>]}<tool_call|><|tool_response>"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "continuity_audit");
    assert_eq!(parsed.status, "needs_context");
    assert_eq!(
        parsed.proposed_actions[0]["action_type"].as_str(),
        Some("request_context_documents")
    );
    assert_eq!(parsed.proposed_actions[0]["document_ids"].as_array().expect("ids").len(), 3);
    assert!(!parsed.user_visible_text.contains("<|tool_call"));
}

/// Checks that continuity audit parser recovers top level request context documents.
#[test]
fn continuity_audit_parser_recovers_top_level_request_context_documents() {
    let parsed = parse_continuity_audit_response(
        r#"```json
{
  "workflow": "continuity_audit",
  "request_context_documents": [
    "world-entry:entry_bell_moon_theatre",
    "world-entry:entry_madame_kuroe"
  ],
  "user_visible_text": "Requesting more sources."
}
```"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "continuity_audit");
    assert_eq!(parsed.status, "needs_context");
    assert_eq!(parsed.proposed_actions[0]["document_ids"].as_array().expect("ids").len(), 2);
}

/// Checks that continuity audit parser recovers provider neutral findings array.
#[test]
fn continuity_audit_parser_recovers_provider_neutral_findings_array() {
    let parsed = parse_continuity_audit_response(
        r#"{
  "overview": "Two continuity findings.",
  "issues": [
    {
      "severity": "High",
      "finding": "Yuzuki is harmed by sunlight, but the scene puts her in noon sun.",
      "suggested_action": "Move the scene to night."
    },
    {
      "severity": "Warning",
      "problem": "The theatre is described as both open and abandoned."
    }
  ]
}"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "continuity_audit");
    assert_eq!(parsed.user_visible_text, "Two continuity findings.");
    assert_eq!(parsed.proposed_actions.len(), 2);
    assert_eq!(parsed.proposed_actions[0]["action_type"].as_str(), Some("create_continuity_issue"));
    assert_eq!(
        parsed.proposed_actions[1]["message"].as_str(),
        Some("The theatre is described as both open and abandoned.")
    );
    assert!(parsed.proposed_actions[1].get("problem").is_none());
}

/// Checks that continuity audit parser accepts decomposed phase metadata.
#[test]
fn continuity_audit_parser_accepts_decomposed_phase_metadata() {
    let parsed = parse_continuity_audit_response(
        r#"{
  "workflow": "continuity_audit",
  "status": "success",
  "user_visible_text": "One bounded section issue.",
  "proposed_actions": [
    {
      "action_type": "create_continuity_issue",
      "severity": "Info",
      "message": "A soft continuity issue was found in the bounded section.",
      "suggested_action": "Review whether the section needs a clarifying line."
    }
  ],
  "metadata": {
    "route_mode": "decomposed",
    "bounded_target": "Scene 2"
  },
  "warnings": [],
  "errors": []
}"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "continuity_audit");
    assert_eq!(parsed.status, "success");
    assert_eq!(parsed.metadata["route_mode"].as_str(), Some("decomposed"));
    assert_eq!(parsed.proposed_actions[0]["severity"].as_str(), Some("Info"));
}

/// Checks that continuity audit parser recovers descriptive workflow payload.
#[test]
fn continuity_audit_parser_recovers_descriptive_workflow_payload() {
    let parsed = parse_continuity_audit_response(
        r#"```json
{
  "workflow": "Continuity Audit initiated against Manuscript text using Loaded Facts.",
  "continuity_audit": [
    {
      "issue_id": "CI-001",
      "description": "Direct contradiction: Yuzuki casts a reflection despite having none.",
      "severity": "High",
      "create_continuity_issue": {
        "issue_type": "Direct Contradiction",
        "source_text": "cast a clear reflection",
        "resolution_suggestion": "Change the beat so Yuzuki casts no reflection."
      }
    }
  ]
}
```"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "continuity_audit");
    assert_eq!(parsed.proposed_actions.len(), 1);
    assert_eq!(parsed.proposed_actions[0]["action_type"].as_str(), Some("create_continuity_issue"));
    assert_eq!(
        parsed.proposed_actions[0]["message"].as_str(),
        Some("Direct contradiction: Yuzuki casts a reflection despite having none.")
    );
    assert_eq!(
        parsed.proposed_actions[0]["suggested_action"].as_str(),
        Some("Change the beat so Yuzuki casts no reflection.")
    );
    assert!(parsed.proposed_actions[0].get("create_continuity_issue").is_none());
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| { warning.contains("non-standard workflow field") }));
}
