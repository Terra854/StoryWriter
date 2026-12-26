//! Check owner isolation and cancellation against a controlled monotonic timeline.
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use storytelling_ai_canvas_lib::services::ai_harness::{
    execution::Clock,
    operations::{OperationEvent, OperationOwner, Registry},
};
use uuid::Uuid;

/// Changing the fake time must not require sleeping through a real preview lifetime.
#[derive(Default)]
struct Timeline(AtomicU64);
impl Clock for Timeline {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// Allocate a fresh operation ID for each possible admission race.
fn owner() -> OperationOwner {
    OperationOwner {
        operation_id: Uuid::new_v4(),
        window: "primary".into(),
        session_id: "session".into(),
        target_id: "chapter-1".into(),
    }
}

/// The approval must still be valid at the very first disclosure, even after preflight.
#[test]
fn expiry_is_exclusive_and_only_guards_first_disclosure() {
    let clock = Arc::new(Timeline::default());
    let registry = Registry::new(clock.clone());
    let started = registry.register(owner(), 300_000, 0, |_| {}).unwrap();
    let late = registry.register(owner(), 300_000, 0, |_| {}).unwrap();
    clock.0.store(299_999, Ordering::SeqCst);
    assert_eq!(started.admit().unwrap(), 1);
    clock.0.store(300_000, Ordering::SeqCst);
    assert_eq!(started.admit().unwrap(), 2);
    assert_eq!(late.admit().unwrap_err(), "preview_expired");
    for ordinal in 3..=12 {
        assert_eq!(started.admit().unwrap(), ordinal);
    }
    assert_eq!(started.admit().unwrap_err(), "attempt_limit");
    clock.0.store(600_000, Ordering::SeqCst);
    assert_eq!(started.admit().unwrap_err(), "deadline_exceeded");
}

/// Duplicate or foreign submissions cannot take ownership or revive cancelled work.
#[test]
fn cancellation_before_registration_and_window_shutdown_are_sticky() {
    let registry = Registry::new(Arc::new(Timeline::default()));
    let early = owner();
    assert_eq!(registry.cancel("primary", early.operation_id), "cancelled");
    assert!(registry.register(early, 300_000, 0, |_| {}).is_err());
    let submitted = owner();
    let run = registry.register(submitted.clone(), 300_000, 1, |_| {}).unwrap();
    assert!(registry.register(submitted.clone(), 300_000, 1, |_| {}).is_err());
    assert_eq!(registry.cancel("foreign", submitted.operation_id), "not_owned");
    assert_eq!(run.admit().unwrap(), 1);
    registry.cancel_window("primary");
    assert_eq!(run.admit().unwrap_err(), "cancelled");
    assert_eq!(registry.cancel("primary", submitted.operation_id), "already_terminal");
}

/// Cancellation drops stalled work locally, filters late deltas and emits exactly one terminal.
#[test]
fn stop_does_not_wait_for_transport_or_allow_retries() {
    tauri::async_runtime::block_on(async {
        let registry = Registry::new(Arc::new(Timeline::default()));
        let submitted = owner();
        let events = Arc::new(Mutex::new(Vec::<OperationEvent>::new()));
        let captured = events.clone();
        let run = registry
            .register(submitted.clone(), 300_000, 0, move |event| {
                captured.lock().unwrap().push(event);
            })
            .unwrap();
        let (ready, connected) = tokio::sync::oneshot::channel();
        let worker = run.clone();
        let pending = tokio::spawn(async move {
            worker
                .run(async {
                    worker.admit()?;
                    ready.send(()).unwrap();
                    std::future::pending::<Result<(), String>>().await
                })
                .await
        });
        connected.await.unwrap();
        let before = Instant::now();
        assert_eq!(registry.cancel("primary", submitted.operation_id), "cancelled");
        assert!(before.elapsed() < Duration::from_secs(1));
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(1), pending)
                .await
                .unwrap()
                .unwrap()
                .unwrap_err(),
            "cancelled"
        );
        run.delta("late");
        assert_eq!(run.admit().unwrap_err(), "cancelled");
        let log = events.lock().unwrap();
        assert_eq!(
            log.iter().map(|e| e.kind.as_str()).collect::<Vec<_>>(),
            ["started", "terminal"]
        );
        assert!(log.windows(2).all(|pair| pair[0].sequence < pair[1].sequence));
        assert_eq!(log[1].payload["status"], "cancelled");
        assert_eq!(log[1].payload["remote_shutdown"], "unknown");
    });
}

/// Every section shares the same bounded attempt counter and absolute deadline.
#[test]
fn section_retries_share_one_budget() {
    let registry = Registry::new(Arc::new(Timeline::default()));
    let run = registry.register(owner(), 300_000, 2, |_| {}).unwrap();
    for index in 1..=20 {
        assert_eq!(run.admit().unwrap(), index);
    }
    assert_eq!(run.admit().unwrap_err(), "attempt_limit");
    assert!(registry.register(owner(), 300_000, 129, |_| {}).is_err());
}

/// Measure the real offline path from planning through the first owner-visible event.
/// This is a local processing benchmark. Synthetic frames do not estimate model speed.
#[test]
fn synthetic_section_performance_and_stop() {
    use serde_json::json;
    use storytelling_ai_canvas_lib::{
        models::{ai_harness_assistant_chat::AssistantModelMessage, model_profile::ModelProfile},
        services::ai_harness::{
            document_sections::bounded_sections,
            execution::{
                attempt_budget, AttemptProvider, AttemptRequest, MonotonicClock, ProviderEvent,
            },
            model_client::{phase, send_chat_completion_with_options, with_provider},
            model_connection_profiles::ChatCompletionOptions,
        },
    };

    /// Supply a small, explicitly terminated text event only after target selection.
    struct Frames;
    impl AttemptProvider for Frames {
        fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
            assert!(request.section_id.is_some());
            Ok(vec![
                ProviderEvent {
                    elapsed_ms: 0,
                    event: json!({"kind":"frame","text":"data: {\"choices\":[{\"delta\":{\"content\":\"Ready.\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n"}),
                },
                ProviderEvent { elapsed_ms: 0, event: json!({"kind":"end"}) },
            ])
        }
    }

    let document = (1..=64)
        .map(|index| {
            format!("# Passage {index}\n\n{}\n\n", "The ferry passed the quay. ".repeat(420))
        })
        .collect::<String>();
    let input_bytes = document.len();
    let clock = Arc::new(MonotonicClock::default());
    let registry = Registry::new(clock);
    let submitted = owner();
    let first_delta = Arc::new(Mutex::new(None));
    let observed = first_delta.clone();
    let started = Instant::now();
    let sections = bounded_sections(&document, 12_288).unwrap();
    assert_eq!(sections.len(), 64);
    let run = registry
        .register(submitted.clone(), 300_000, sections.len(), move |event| {
            if event.kind == "delta" {
                observed.lock().unwrap().get_or_insert_with(|| started.elapsed());
            }
        })
        .unwrap();
    tauri::async_runtime::block_on(async {
        let (ready, waiting) = tokio::sync::oneshot::channel();
        let worker = run.clone();
        let task = tokio::spawn(async move {
            let profile: ModelProfile = serde_json::from_value(json!({
                "id":"fixture","name":"Fixture","request_mode":"chat",
                "model_service_address":"https://offline.invalid/v1","model_name":"artificial",
                "context_limit":32768,"decomposition_enabled":true
            }))
            .unwrap();
            let options = ChatCompletionOptions::broad_markdown_rewrite(&profile);
            let mut max_input = 0;
            let work = async {
                for target in sections {
                    let messages =
                        [AssistantModelMessage { role: "user".into(), content: target.text }];
                    let budget = attempt_budget(profile.context_limit, &messages, options)?;
                    max_input = max_input.max(budget.input);
                    assert!(budget.input + budget.granted + budget.margin <= profile.context_limit);
                    let reply = phase(
                        "section",
                        Some(target.id),
                        send_chat_completion_with_options(&profile, &messages, options),
                    )
                    .await?;
                    assert_eq!(reply, "Ready.");
                }
                // Simulate a hung follow-up after the measured section sends.
                worker.admit()?;
                ready.send(max_input).unwrap();
                std::future::pending::<Result<(), String>>().await
            };
            worker.run(with_provider(profile.clone(), Arc::new(Mutex::new(Frames)), work)).await
        });
        let max_input = waiting.await.expect("all bounded sends should succeed");
        let elapsed = started.elapsed();
        let stop = Instant::now();
        assert_eq!(registry.cancel("primary", submitted.operation_id), "cancelled");
        let acknowledged = stop.elapsed();
        assert!(acknowledged < Duration::from_secs(1));
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(1), task).await.unwrap().unwrap().unwrap_err(),
            "cancelled"
        );
        assert_eq!(run.admit().unwrap_err(), "cancelled");
        let first = first_delta.lock().unwrap().expect("missing owner-visible delta");
        println!("synthetic input_bytes={input_bytes} sections=64 peak_estimated_input={max_input} window=32768 first_delta_us={} sections_us={} stop_ack_us={}",
            first.as_micros(),elapsed.as_micros(),acknowledged.as_micros());
    });
}
