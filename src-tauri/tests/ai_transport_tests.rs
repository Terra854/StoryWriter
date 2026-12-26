//! Exercise wire-level completion evidence without a server or a configured profile.
use storytelling_ai_canvas_lib::services::ai_harness::{
    model_connection_profiles::{parse_openai_chat_content, parse_openai_chat_stream_content},
    stream_decoder::{decode_json, StreamDecoder},
};

/// Reproduce both audit failures with syntactically valid but incomplete replies.
#[test]
fn partial_results_are_never_successful_completions() {
    let early = "data: {\"choices\":[{\"delta\":{\"content\":\"unfinished\"}}]}\n\n";
    assert_eq!(parse_openai_chat_stream_content(early).unwrap_err(), "interrupted");
    let json = r#"{"choices":[{"message":{"content":"unfinished"},"finish_reason":"length"}]}"#;
    assert_eq!(parse_openai_chat_content(json).unwrap_err(), "truncated");
    let length = format!(
        "{early}data: {{\"choices\":[{{\"finish_reason\":\"length\"}}]}}\n\ndata: [DONE]\n\n"
    );
    assert_eq!(parse_openai_chat_stream_content(&length).unwrap_err(), "truncated");
    assert_eq!(
        parse_openai_chat_stream_content(&format!("{early}data: [DONE]\n\n")).unwrap_err(),
        "unknown_completion"
    );
    let stop_only = format!("{early}data: {{\"choices\":[{{\"finish_reason\":\"stop\"}}]}}\n\n");
    assert_eq!(parse_openai_chat_stream_content(&stop_only).unwrap_err(), "interrupted");
}

/// A network chunk may end inside an emoji, a field name or between CR and LF.
#[test]
fn every_byte_boundary_keeps_exact_deltas_and_usage() {
    let wire = concat!(
        ": keepalive\r\n\r\n",
        "data: {\"choices\":[\r\ndata: {\"delta\":{\"content\":\"Hé世界\"}}]}\r\n\r\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\" 🪶\"},\"finish_reason\":\"stop\"}]}\n\n",
        "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":4}}\n\n",
        "data: [DONE]\n\n"
    )
    .as_bytes();
    for pos in 0..=wire.len() {
        let mut decoder = StreamDecoder::new(wire.len());
        let mut deltas = decoder.push(&wire[..pos]).expect("first fragment");
        deltas.extend(decoder.push(&wire[pos..]).expect("second fragment"));
        assert_eq!(deltas.concat(), "Hé世界 🪶", "split {pos}");
        let reply = decoder.finish().expect("complete stream");
        assert_eq!(reply.content, "Hé世界 🪶");
        assert_eq!(reply.usage.input_tokens, Some(12));
        assert_eq!(reply.usage.output_tokens, Some(4));
    }
}

/// Deliberately send one byte at a time, then overflow the cumulative byte ceiling.
#[test]
fn partial_frames_stay_bounded_and_invalid_utf8_is_rejected() {
    let mut bounded = StreamDecoder::new(3);
    for byte in b"dat" {
        assert!(bounded.push(&[*byte]).unwrap().is_empty());
    }
    assert_eq!(bounded.push(b"a").unwrap_err(), "response_too_large");
    let mut invalid = StreamDecoder::new(256);
    assert_eq!(invalid.push(b"data: \xff\n\n").unwrap_err(), "invalid_response");
    assert_eq!(decode_json(b"1234", 3).unwrap_err(), "response_too_large");
    assert_eq!(decode_json(b"{", 3).unwrap_err(), "invalid_response");
}

/// A refusal, tool invocation or hidden reasoning must not become a proposed edit.
#[test]
fn non_text_events_and_missing_stop_evidence_fail_closed() {
    for (raw, reason) in [
        (r#"{"choices":[{"message":{"content":"x"}}]}"#, "unknown_completion"),
        (
            r#"{"choices":[{"message":{"content":"x","refusal":"no"},"finish_reason":"stop"}]}"#,
            "refused",
        ),
        (
            r#"{"choices":[{"message":{"content":"x"},"finish_reason":"content_filter"}]}"#,
            "refused",
        ),
        (
            r#"{"choices":[{"message":{"content":"x"},"finish_reason":"tool_calls"}]}"#,
            "unknown_completion",
        ),
        (r#"{"choices":[]}"#, "invalid_response"),
    ] {
        assert_eq!(parse_openai_chat_content(raw).unwrap_err(), reason);
    }
    let mut stream = StreamDecoder::new(1024);
    assert!(stream
        .push(b"data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"hidden\"}}]}\n\n")
        .unwrap()
        .is_empty());
    assert_eq!(
        stream.push(b"data: {\"choices\":[{\"delta\":{\"refusal\":\"denied\"}}]}\n\n").unwrap_err(),
        "refused"
    );
    let json = br#"{"choices":[{"message":{"content":"ok"},"finish_reason":"stop"}]}"#;
    let reply = decode_json(json, json.len()).unwrap();
    assert_eq!(reply.content, "ok");
    assert_eq!(reply.usage.input_tokens, None);
    assert_eq!(reply.usage.output_tokens, None);
}

/// A structured message stays buffered when even the first brace arrives in a later event.
#[test]
fn structured_content_is_buffered_and_terminal_failures_are_sticky() {
    let mut decoder = StreamDecoder::new(4096);
    for content in [" ", "{", "\"private_control\":true}"] {
        let frame = serde_json::json!({"choices":[{"delta":{"content":content}}]});
        assert!(decoder.push(format!("data: {frame}\n\n").as_bytes()).unwrap().is_empty());
    }
    let truncated = b"data: {\"choices\":[{\"finish_reason\":\"length\"}]}\n\n";
    assert_eq!(decoder.push(truncated).unwrap_err(), "truncated");
    assert_eq!(decoder.push(b"data: [DONE]\n\n").unwrap_err(), "truncated");
    assert_eq!(decoder.finish().unwrap_err(), "truncated");
}

/// A plausible fragment followed by disconnect cannot stage an edit or a clean audit.
#[tokio::test]
async fn partial_workflow_output_cannot_be_reviewed_or_repaired_as_success() {
    use serde_json::json;
    use std::sync::{Arc, Mutex};
    use storytelling_ai_canvas_lib::services::{
        ai_harness::{
            execution::*, model_client::with_provider, selection_edit::run_selection_edit,
        },
        continuity::continuity_audit::run_continuity_audit,
        project_store::project_lifecycle,
    };
    /// The provider sees only the workflow-selected phase, never actual author data.
    #[derive(Default)]
    struct Broken(Vec<String>);
    impl AttemptProvider for Broken {
        fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
            self.0.push(request.phase.clone());
            Ok(vec![
                ProviderEvent {
                    elapsed_ms: 1,
                    event: json!({"kind":"frame","text":"data: {\"choices\":[{\"delta\":{\"content\":\"unfinished\"}}]}\n\n"}),
                },
                ProviderEvent { elapsed_ms: 2, event: json!({"kind":"disconnect"}) },
            ])
        }
    }
    let root = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(root.path(), "Disconnected").unwrap();
    let provider = Arc::new(Mutex::new(Broken::default()));
    let profile=serde_json::from_value(json!({"id":"isolated","name":"Offline","model_name":"test",
        "model_service_address":"http://test.invalid/v1","request_mode":"chat","context_limit":32768})).unwrap();
    with_provider(profile,provider.clone(),async{
        for workflow in ["rewrite","expand","condense","continuity_audit"] {
            let request=json!({"workflow":workflow,"project_path":project.path,"story_id":"story-main","document_id":"chapter-1",
                "loaded_document":{"story_id":"story-main","document_id":"chapter-1","title":"One","content":"Hello","word_count":1,"scene_count":1},
                "selection":{"start":0,"end":5,"text":"Hello"}});
            let error=if workflow=="continuity_audit" {
                run_continuity_audit(serde_json::from_value(request).unwrap()).await.unwrap_err()
            }else{
                run_selection_edit(serde_json::from_value(request).unwrap(),workflow).await.unwrap_err()
            };
            assert_eq!(error,"interrupted");
        }
    }).await;
    assert_eq!(provider.lock().unwrap().0, ["rewrite", "expand", "condense", "continuity_audit"]);
}
