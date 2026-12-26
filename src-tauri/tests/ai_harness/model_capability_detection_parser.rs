// Validates Model Capability Detection parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::services::ai_harness::model_capability_detection::parse_capability_probe;

/// Checks that capability parser reads structured probe json.
#[test]
fn capability_parser_reads_structured_probe_json() {
    let report = parse_capability_probe(
        r#"{
          "context_limit_observed": 65536,
          "structured_output": {"ok": true},
          "warnings": []
        }"#,
        32768,
    );

    assert_eq!(report.context_limit_claimed, Some(65536));
    assert_eq!(report.context_limit_observed, None);
    assert_eq!(report.structured_output.valid_trials, 1);
    assert_eq!(report.structured_output.recovery_required, 0);
    assert_eq!(report.structured_output_reliability, "single_trial");
    assert_eq!(report.long_form_suitability, "unknown");
}

/// Checks that capability parser recovers json from extra model text.
#[test]
fn capability_parser_recovers_json_from_extra_model_text() {
    let report = parse_capability_probe(
        r#"Here is the result:
        {"context_limit_observed":8192,"structured_output":{"ok":true},"warnings":[]}
        Done."#,
        32768,
    );

    assert_eq!(report.context_limit_claimed, Some(8192));
    assert_eq!(report.context_limit_observed, None);
    assert_eq!(report.structured_output.valid_trials, 1);
    assert_eq!(report.structured_output.recovery_required, 1);
    assert_eq!(report.structured_output_reliability, "recovered_trial");
    assert!(report.warnings.iter().any(|warning| warning.contains("Recovered capability JSON")));
}

/// Checks that capability parser records unparseable output as low reliability.
#[test]
fn capability_parser_distinguishes_unparseable_output_from_a_claim() {
    let report = parse_capability_probe("not json", 4096);

    assert_eq!(report.context_limit_observed, None);
    assert_eq!(report.configured_context_limit, 4096);
    assert_eq!(report.structured_output.valid_trials, 0);
    assert_eq!(report.structured_output_reliability, "not_demonstrated");
    assert_eq!(report.long_form_suitability, "unknown");
    assert!(report.warnings.iter().any(|warning| warning.contains("parseable capability JSON")));
}
