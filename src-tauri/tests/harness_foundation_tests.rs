// Check the offline runner boundary without reading any application settings.
#[path = "support/harness.rs"]
mod harness;

use harness::*;
use serde_json::json;
use storytelling_ai_canvas_lib::{
    models::harness_execution::*,
    services::ai_harness::{execution::*, request_identity::*},
};

#[test]
fn fingerprints_track_order_and_revisions_but_ignore_transport_noise() {
    let first = json!({"model":"m","api_key":"private","operation_id":"a","sources":[1,2],"scope_revision":1});
    let same = json!({"scope_revision":1,"sources":[1,2],"operation_id":"b","model":"m"});
    assert_eq!(fingerprint(&first), fingerprint(&same));
    assert_ne!(
        fingerprint(&first),
        fingerprint(&json!({"model":"m","sources":[2,1],"scope_revision":1}))
    );
    assert_ne!(
        fingerprint(&first),
        fingerprint(&json!({"model":"m","sources":[1,2],"scope_revision":2}))
    );
}

#[test]
fn offline_modes_cannot_fall_back_to_network_or_another_fixture() {
    let mut env = OfflineHarness::new();
    assert_ne!(env.profiles[0], env.profiles[1]);
    assert!(env.root.path().is_dir());
    assert!(env.credentials.is_empty());
    let request = AttemptRequest {
        task_id: "chapter".into(),
        phase: "draft".into(),
        section_id: None,
        attempt_index: 1,
        expected_request_digest: "digest".into(),
    };
    assert!(env.provide(&request).is_err());
    assert_eq!(env.captured.len(), 1);
    let gate = Admission::new(100, 1);
    assert_eq!(gate.admit(env.clock.now_ms()).unwrap(), 1);
    assert_eq!(gate.admit(1).unwrap_err(), "attempt_limit");
    gate.revoke();
    assert_eq!(gate.admit(2).unwrap_err(), "cancelled");
    env.clock.advance(100);
    assert_eq!(Admission::new(100, 2).admit(env.clock.now_ms()).unwrap_err(), "deadline_exceeded");
}

#[test]
fn versioned_records_round_trip_unknown_usage() {
    let run = RunRecord::new(ExecutionMode::Replay);
    let encoded = serde_json::to_value(&run).unwrap();
    assert_eq!(encoded["mode"], "replay");
    assert_eq!(encoded["schema_version"], 1);
    assert!(encoded["usage"]["input_tokens"].is_null());
    assert_eq!(serde_json::from_value::<RunRecord>(encoded).unwrap(), run);
    assert!(serde_json::from_str::<ExecutionMode>("\"unknown\"").is_err());
}
