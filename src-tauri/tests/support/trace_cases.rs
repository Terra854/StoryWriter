// Verifies recovery traces without opening a project, a model endpoint or the native vault.
use std::fs;
use storytelling_ai_canvas_lib::models::ai_harness_structured_responses::StructuredResponseInterpretRequest;
use storytelling_ai_canvas_lib::services::ai_harness::{
    response_recovery::{interpret_structured_response, recovery_trace},
    trace_writer::CaptureStore,
};

/// Exercise the real malformed-envelope parser, which may contain arbitrary provider text.
fn recovery(
    raw: &str,
) -> storytelling_ai_canvas_lib::models::ai_harness_structured_responses::ResponseRecoveryTrace {
    let interpretation = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: "assistant_chat".into(),
        raw_response: raw.into(),
    })
    .unwrap();
    recovery_trace(raw, &interpretation)
}

/// A disabled capture cannot create raw artifacts or disclose text through parser errors.
#[test]
fn default_trace_has_only_operational_fields() {
    let root = tempfile::tempdir().unwrap();
    let app = tempfile::tempdir().unwrap();
    let store = CaptureStore::new(root.path(), app.path()).unwrap();
    let raw = "SECRET-SENTINEL EXCLUDED-TITLE EXCLUDED-ID EXCLUDED-BODY";
    let trace = recovery(raw);
    let serialized = serde_json::to_string(&trace).unwrap();
    assert!(!serialized.contains("raw_response"));
    assert!(!serialized.contains("SECRET-SENTINEL"));
    store.record(&trace, raw, 10).unwrap();
    let status = store.manage("status", None, 10).unwrap();
    assert!(!status.enabled);
    assert!(!std::path::Path::new(&status.location).exists());
    let evidence = fs::read_to_string(root.path().join("ai/traces/recovery-v2.jsonl")).unwrap();
    assert!(evidence.contains("assistant_chat") && evidence.contains("recovered"));
    assert!(!evidence.contains("SENTINEL") && !evidence.contains("EXCLUDED"));
}

/// Only safe control envelopes can be captured. Expiration applies before reads and writes.
#[test]
fn opted_in_capture_expires_and_purges_legacy_content() {
    let root = tempfile::tempdir().unwrap();
    let app = tempfile::tempdir().unwrap();
    let store = CaptureStore::new(root.path(), app.path()).unwrap();
    let legacy = root.path().join("ai/traces/response-recovery.jsonl");
    fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    fs::write(&legacy, r#"{"raw_response":"secret"}"#).unwrap();
    let status = store.manage("enable", Some(30), 100).unwrap();
    assert!(status.enabled && !legacy.exists());
    assert_eq!(status.expires_at, Some(130));
    let safe = r#"{"workflow":"assistant_chat","status":"error"}"#;
    store.record(&recovery(safe), safe, 129).unwrap();
    let path = std::path::Path::new(&status.location);
    assert!(fs::read_to_string(path).unwrap().contains("assistant_chat"));
    let unsafe_raw = r#"{"workflow":"assistant_chat","status":"error","secret":"EXCLUDED"}"#;
    assert!(store.record(&recovery(unsafe_raw), unsafe_raw, 129).is_err());
    assert!(!fs::read_to_string(path).unwrap().contains("EXCLUDED"));
    assert!(!store.manage("status", None, 130).unwrap().enabled);
    assert!(!path.exists());
    store.manage("enable", Some(30), 131).unwrap();
    store.record(&recovery(safe), safe, 132).unwrap();
    store.manage("purge", None, 133).unwrap();
    assert!(!path.exists());
}

/// Broken destinations must be reported without embedding project paths in diagnostics.
#[test]
fn failed_write_and_incomplete_purge_are_visible() {
    let root = tempfile::tempdir().unwrap();
    let app = tempfile::tempdir().unwrap();
    let store = CaptureStore::new(root.path(), app.path()).unwrap();
    let status = store.manage("enable", Some(30), 10).unwrap();
    let path = std::path::Path::new(&status.location);
    fs::create_dir_all(path).unwrap();
    let raw = r#"{"workflow":"assistant_chat","status":"error"}"#;
    let failure = store.record(&recovery(raw), raw, 11).unwrap_err();
    assert!(!failure.contains(root.path().to_str().unwrap()));
    assert!(store.manage("purge", None, 12).is_err());
    assert!(path.is_dir());
}
