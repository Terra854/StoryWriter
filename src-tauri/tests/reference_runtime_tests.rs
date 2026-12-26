//! Verify reference identity using only disposable weights and artificial metadata.
use serde_json::json;
use std::path::Path;
use storytelling_ai_canvas_lib::services::stress_runner::reference_runtime::*;

/// A self-contained identity for the temporary three-byte file and loopback double.
/// The tests can run without installed weights, a saved profile or a live server.
const EXAMPLE: &str = r#"{
    "schema_version": 1, "runtime": "llama.cpp", "build_info": "test-build",
    "base_url": "http://127.0.0.1:8080/v1", "model_alias": "offline-fixture",
    "repository": "fixture/test-model", "revision": "0123456789abcdef0123456789abcdef01234567",
    "quantization": "test", "filename": "fixture.gguf",
    "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    "total_slots": 1, "context_per_slot": 32768
}"#;

#[test]
fn reference_fields_are_required_but_usage_is_optional() {
    let root = tempfile::tempdir().unwrap();
    let m: ReferenceManifest = serde_json::from_str(EXAMPLE).unwrap();
    let file = root.path().join(&m.filename);
    std::fs::write(&file, b"abc").unwrap();
    assert!(m.verify_local(&m.base_url, &m.base_url, &m.model_alias, &file).is_ok());
    let ids = json!({"data":[{"id":m.model_alias}]});
    let props = json!({"model_path":file,"model_alias":m.model_alias,"build_info":m.build_info,"total_slots":1,
        "default_generation_settings":{"n_ctx":32768}});
    m.verify_server(&file, &ids, &props).unwrap();
    for key in
        ["model_alias", "build_info", "total_slots", "default_generation_settings", "model_path"]
    {
        let mut bad = props.clone();
        bad[key] = json!(null);
        assert!(m.verify_server(&file, &ids, &bad).is_err(), "{key}");
    }
    assert!(m.verify_server(Path::new("other"), &ids, &props).is_err());
    assert!(m.verify_server(&file, &json!({"data":[]}), &props).is_err());
    assert!(m.verify_local("http://other.invalid/v1", &m.base_url, &m.model_alias, &file).is_err());
    std::fs::write(&file, b"different weights").unwrap();
    assert!(m.verify_local(&m.base_url, &m.base_url, &m.model_alias, &file).is_err());
}

#[tokio::test]
async fn malformed_confirmation_is_rejected_before_contact() {
    let root = tempfile::tempdir().unwrap();
    let manifest = root.path().join("manifest.json");
    std::fs::write(&manifest, EXAMPLE).unwrap();
    let err = verify_reference(
        "http://other.invalid/v1",
        "http://other.invalid/v1",
        "wrong",
        &manifest,
        &manifest,
    )
    .await
    .unwrap_err();
    assert_eq!(err, "runtime_mismatch: base_url");
}

/// Bounded, loopback-only double. A wrong build or a server-supplied path must stop disclosure.
struct ReferenceDouble {
    base: String,
    sent: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    identity: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
    join: Option<std::thread::JoinHandle<()>>,
}
impl ReferenceDouble {
    /// Emit deterministic metadata and usage, never contacting any service installed on the host.
    fn start(file: std::path::PathBuf, mut m: ReferenceManifest) -> Self {
        use std::{
            io::{BufRead, BufReader, Read, Write},
            sync::{
                atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
                Arc,
            },
        };
        let socket = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        socket.set_nonblocking(true).unwrap();
        let base = format!("http://{}/v1", socket.local_addr().unwrap());
        let sent = Arc::new(AtomicUsize::new(0));
        let identity = Arc::new(AtomicUsize::new(0));
        let done = Arc::new(AtomicBool::new(false));
        m.base_url = base.clone();
        let (counter, version, stop) = (sent.clone(), identity.clone(), done.clone());
        let join = std::thread::spawn(move || {
            while !stop.load(SeqCst) {
                let Ok((mut stream, _)) = socket.accept() else {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    continue;
                };
                // Winsock children inherit the listener mode. Wait for the request headers
                // instead of treating a scheduling gap between connect and write as EOF.
                stream.set_nonblocking(false).unwrap();
                stream.set_read_timeout(Some(std::time::Duration::from_secs(3))).unwrap();
                let mut reader = BufReader::new(&stream);
                let mut line = String::new();
                if reader.read_line(&mut line).expect("read request line") == 0 {
                    continue;
                }
                let mut bytes = 0;
                loop {
                    let mut field = String::new();
                    if reader.read_line(&mut field).expect("read request header") == 0
                        || field.trim().is_empty()
                    {
                        break;
                    }
                    if let Some(n) = field.to_lowercase().strip_prefix("content-length:") {
                        bytes = n.trim().parse().unwrap();
                    }
                }
                let mut body = vec![0; bytes];
                reader.read_exact(&mut body).unwrap();
                let response=if line.starts_with("GET /v1/models "){
                    json!({"data":[{"id":m.model_alias}]})
                }else if line.starts_with("GET /props "){
                    json!({"build_info":if version.load(SeqCst)==1 {"changed"} else {&m.build_info},
                        "model_alias":m.model_alias, "model_path":if version.load(SeqCst)==2{json!("untrusted.gguf")}else{json!(file)},
                        "total_slots":1,"default_generation_settings":{"n_ctx":32768}})
                }else{
                    assert!(line.starts_with("POST /v1/chat/completions "));
                    counter.fetch_add(1,SeqCst);
                    let request:serde_json::Value=serde_json::from_slice(&body).unwrap();
                    assert_eq!(request["model"],m.model_alias);
                    // JSON-object mode alone allowed a different key on the actual reference.
                    let format = &request["response_format"];
                    assert_eq!(format["type"], "json_schema");
                    let schema = &format["json_schema"]["schema"];
                    assert_eq!(schema["required"], json!(["text"]));
                    assert_eq!(schema["properties"]["text"]["type"], "string");
                    assert_eq!(schema["additionalProperties"], false);
                    assert!(request["max_tokens"].as_u64().unwrap()>=1024);
                    json!({"choices":[{"message":{"content":json!({"text":"The tide turned."}).to_string()},"finish_reason":"stop"}],
                        "usage":{"prompt_tokens":14,"completion_tokens":8}})
                }.to_string();
                write!(stream,"HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{}",response.len(),response).unwrap();
            }
        });
        Self { base, sent, identity, done, join: Some(join) }
    }
}
impl Drop for ReferenceDouble {
    fn drop(&mut self) {
        self.done.store(true, std::sync::atomic::Ordering::SeqCst);
        self.join.take().unwrap().join().unwrap();
    }
}

/// A synthetic server is the sole destination in this process. Every run uses disposable files.
#[test]
fn confirmed_reference_is_revalidated_for_retries_and_wrappers() {
    use std::{fs, sync::atomic::Ordering::SeqCst};
    use storytelling_ai_canvas_lib::{
        harness_cli::long_form_generation::run_with_execution_cli,
        models::stress_runner_long_form_generation::{LongFormGenerationRequest, RunnerExecution},
        services::{
            ai_harness::{
                execution::AttemptRequest, model_connection_profiles::save_model_profile,
            },
            stress_runner::live::LiveProvider,
        },
    };
    let root = tempfile::tempdir().unwrap();
    let original = std::env::var_os("STORYWRITER_APP_DATA_DIR");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", root.path());
    let mut m: ReferenceManifest = serde_json::from_str(EXAMPLE).unwrap();
    let file = root.path().join(&m.filename);
    fs::write(&file, b"abc").unwrap();
    let server = ReferenceDouble::start(file.clone(), m.clone());
    m.base_url = server.base.clone();
    let manifest = root.path().join("approved.json");
    fs::write(&manifest, serde_json::to_vec(&m).unwrap()).unwrap();
    let id = save_model_profile(
        serde_json::from_value(json!({"profile":{
        "name":"Disposable","model_service_address":server.base,"model_name":m.model_alias,
        "context_limit":32768,"request_mode":"chat"}}))
        .unwrap(),
    )
    .unwrap()
    .active_profile_id
    .unwrap();
    let options: RunnerExecution =
        serde_json::from_value(json!({"schema_version":1,"mode":"live","profile":id,
        "confirm_endpoint":server.base,"runtime_manifest":manifest,"model_file":file}))
        .unwrap();
    let scenario = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/fixtures/stress/long-form-generation-harness.scenario.json");
    let request: LongFormGenerationRequest = serde_json::from_value(
        json!({"scenario_path":scenario,"output_dir":root.path(),"max_chapters":1}),
    )
    .unwrap();
    let mut denied = options.clone();
    denied.confirm_endpoint = None;
    assert!(run_with_execution_cli(request.clone(), Some(denied)).is_err());
    let mut provider = LiveProvider::new(&options).unwrap();
    let attempt = AttemptRequest {
        task_id: "task".into(),
        phase: "draft".into(),
        section_id: None,
        attempt_index: 2,
        expected_request_digest: "fixture".into(),
    };
    for invalid in [1, 2] {
        server.identity.store(invalid, SeqCst);
        assert!(provider.provide(&attempt, "synthetic").is_err());
        assert!(run_with_execution_cli(request.clone(), Some(options.clone())).is_err());
    }
    server.identity.store(0, SeqCst);
    fs::write(&file, b"changed").unwrap();
    assert!(provider.provide(&attempt, "synthetic").is_err());
    fs::write(&file, b"abc").unwrap();
    let pristine = fs::read(&manifest).unwrap();
    fs::write(&manifest, b"{}").unwrap();
    assert!(LiveProvider::new(&options).is_err());
    fs::write(&manifest, &pristine).unwrap();
    let mut changed = m.clone();
    changed.revision = "a".repeat(40);
    fs::write(&manifest, serde_json::to_vec(&changed).unwrap()).unwrap();
    assert!(provider.provide(&attempt, "synthetic").is_err());
    fs::write(&manifest, &pristine).unwrap();
    assert_eq!(server.sent.load(SeqCst), 0);
    // Initial metadata, two changed servers and one conflicting revision each made two GETs.
    // The changed local weights were rejected before any metadata request.
    assert_eq!(provider.runtime()["preflight_contacts"], 8);
    let run = run_with_execution_cli(request.clone(), Some(options.clone())).unwrap();
    assert_eq!(run.status, "completed");
    assert_eq!(serde_json::to_value(&run.totals).unwrap()["live_calls"], 1);
    assert_eq!(server.sent.load(SeqCst), 1);
    let wrapper=tauri::async_runtime::block_on(
        storytelling_ai_canvas_lib::cmd::stress_runner_long_form_generation::ipc::run_long_form_generation_harness(
            request.clone(),Some(options.clone()))).unwrap();
    assert_eq!(wrapper.status, run.status);
    assert_eq!(wrapper.totals.live_calls, run.totals.live_calls);
    assert_eq!(server.sent.load(SeqCst), 2);
    server.identity.store(1, SeqCst);
    assert!(tauri::async_runtime::block_on(
        storytelling_ai_canvas_lib::cmd::stress_runner_long_form_generation::ipc::run_long_form_generation_harness(
            request,Some(options.clone()))).is_err());
    assert_eq!(server.sent.load(SeqCst), 2);
    if let Some(value) = original {
        std::env::set_var("STORYWRITER_APP_DATA_DIR", value)
    } else {
        std::env::remove_var("STORYWRITER_APP_DATA_DIR")
    }
}
