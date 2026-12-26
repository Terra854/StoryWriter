// Validates Model Connection Profiles parser recovery for model responses that arrive in imperfect formats.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

use std::time::Duration;
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::AssistantModelMessage;
use storytelling_ai_canvas_lib::models::model_profile::{ModelProfile, TemperatureDefaults};
use storytelling_ai_canvas_lib::services::ai_harness::model_connection_profiles::{
    chat_completion_url, parse_openai_chat_content, parse_openai_chat_stream_content,
    parse_openai_model_count, send_chat_completion_with_options,
    send_chat_completion_with_options_and_timeout_detailed, ChatCompletionOptions,
};

/// Checks that model profile parser reads openai compatible probe responses.
#[test]
fn model_profile_parser_reads_openai_compatible_probe_responses() {
    let models = r#"{"object":"list","data":[{"id":"local-model"},{"id":"other-model"}]}"#;
    assert_eq!(parse_openai_model_count(models).expect("model count"), 2);

    let chat = r#"{"choices":[{"finish_reason":"stop","message":{"content":"pong"}}]}"#;
    assert_eq!(parse_openai_chat_content(chat).expect("content"), "pong");

    let stream = concat!(
        "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"po\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"ng\"}}]}\n\n",
        "data: {\"choices\":[{\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n",
    );
    assert_eq!(parse_openai_chat_stream_content(stream).expect("stream content"), "pong");
}

/// Checks that model profile chat url accepts root or v1 addresses.
#[test]
fn model_profile_chat_url_accepts_root_or_v1_addresses() {
    assert_eq!(
        chat_completion_url("http://localhost:1234"),
        "http://localhost:1234/v1/chat/completions"
    );
    assert_eq!(
        chat_completion_url("http://localhost:1234/v1"),
        "http://localhost:1234/v1/chat/completions"
    );
    assert_eq!(
        chat_completion_url("http://localhost:1234/v1/chat/completions"),
        "http://localhost:1234/v1/chat/completions"
    );
}

/// Checks that chat completion options follow workflow temperature defaults.
#[test]
fn chat_completion_options_follow_workflow_temperature_defaults() {
    let profile = ModelProfile {
        id: "profile-workflow-options".to_string(),
        name: "Workflow Options".to_string(),
        model_service_address: "http://localhost:1234".to_string(),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: TemperatureDefaults { drafting: 0.91, editing: 0.44, analysis: 0.12 },
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };

    let assistant = ChatCompletionOptions::assistant_dialog(&profile);
    assert_eq!(assistant.temperature, 0.91);
    assert_eq!(assistant.top_p, None);
    assert_eq!(assistant.seed, None);
    assert_eq!(assistant.max_tokens, Some(8_192));

    let edit = ChatCompletionOptions::selection_edit(&profile);
    assert_eq!(edit.temperature, 0.44);
    assert_eq!(edit.top_p, None);
    assert_eq!(edit.seed, None);
    assert_eq!(edit.max_tokens, Some(2_048));

    let draft = ChatCompletionOptions::drafting(&profile);
    assert_eq!(draft.temperature, 0.91);
    assert_eq!(draft.top_p, None);
    assert_eq!(draft.seed, None);
    assert_eq!(draft.max_tokens, Some(8_192));

    let deterministic = ChatCompletionOptions::deterministic_analysis();
    assert_eq!(deterministic.temperature, 0.0);
    assert_eq!(deterministic.top_p, Some(1.0));
    assert_eq!(deterministic.seed, Some(42));
    assert_eq!(deterministic.max_tokens, Some(4_096));
}

/// Checks that chat completion options override default sampling.
#[test]
fn chat_completion_options_override_default_sampling() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind endpoint");
    let address = listener.local_addr().expect("local address");
    let (body_tx, body_rx) = mpsc::channel();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).expect("read header");
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = value.trim().parse::<usize>().expect("content length");
                }
            }
        }
        let mut body = vec![0u8; content_length];
        reader.read_exact(&mut body).expect("read body");
        body_tx.send(String::from_utf8(body).expect("utf8 body")).expect("send body");
        let response = r#"{"choices":[{"finish_reason":"stop","message":{"content":"ok"}}]}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            response.len(),
            response
        )
        .expect("write response");
    });

    let profile = ModelProfile {
        id: "profile-options".to_string(),
        name: "Options Endpoint".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };
    let messages =
        vec![AssistantModelMessage { role: "user".to_string(), content: "ping".to_string() }];

    let response = tauri::async_runtime::block_on(send_chat_completion_with_options(
        &profile,
        &messages,
        ChatCompletionOptions::deterministic_analysis(),
    ))
    .expect("chat response");

    assert_eq!(response, "ok");
    let body = body_rx.recv().expect("request body");
    let body: serde_json::Value = serde_json::from_str(&body).expect("json body");
    assert_eq!(body["temperature"], 0.0);
    assert_eq!(body["top_p"], 1.0);
    assert_eq!(body["seed"], 42);
    assert_eq!(body["max_tokens"], 4096);
    assert_eq!(body["stream"], true);
    assert_eq!(body["response_format"]["type"], "json_object");
    server.join().expect("server thread");
}

/// Checks that chat completion omits response format when profile disables it.
#[test]
fn chat_completion_omits_response_format_when_profile_disables_it() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind endpoint");
    let address = listener.local_addr().expect("local address");
    let (body_tx, body_rx) = mpsc::channel();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).expect("read header");
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = value.trim().parse::<usize>().expect("content length");
                }
            }
        }
        let mut body = vec![0u8; content_length];
        reader.read_exact(&mut body).expect("read body");
        body_tx.send(String::from_utf8(body).expect("utf8 body")).expect("send body");
        let response = r#"{"choices":[{"finish_reason":"stop","message":{"content":"ok"}}]}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            response.len(),
            response
        )
        .expect("write response");
    });

    let profile = ModelProfile {
        id: "profile-no-json-format".to_string(),
        name: "No JSON Format".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: false,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };
    let messages =
        vec![AssistantModelMessage { role: "user".to_string(), content: "ping".to_string() }];

    let response = tauri::async_runtime::block_on(send_chat_completion_with_options(
        &profile,
        &messages,
        ChatCompletionOptions::deterministic_analysis(),
    ))
    .expect("chat response");

    assert_eq!(response, "ok");
    let body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("request body")).expect("json body");
    assert!(body.get("response_format").is_none());
    server.join().expect("server thread");
}

/// Checks that chat completion uses streaming response chunks.
#[test]
fn chat_completion_uses_streaming_response_chunks() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind endpoint");
    let address = listener.local_addr().expect("local address");
    let (body_tx, body_rx) = mpsc::channel();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).expect("read header");
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = value.trim().parse::<usize>().expect("content length");
                }
            }
        }
        let mut body = vec![0u8; content_length];
        reader.read_exact(&mut body).expect("read body");
        body_tx.send(String::from_utf8(body).expect("utf8 body")).expect("send body");
        let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
        stream.write_all(header.as_bytes()).expect("write header");
        for chunk in [
            "data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\" world\"}}]}\n\n",
            "data: {\"choices\":[{\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n",
        ] {
            write!(stream, "{:x}\r\n{}\r\n", chunk.len(), chunk).expect("write chunk");
        }
        stream.write_all(b"0\r\n\r\n").expect("finish chunks");
    });

    let profile = ModelProfile {
        id: "profile-streaming".to_string(),
        name: "Streaming Endpoint".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };
    let messages =
        vec![AssistantModelMessage { role: "user".to_string(), content: "ping".to_string() }];

    let response = tauri::async_runtime::block_on(send_chat_completion_with_options(
        &profile,
        &messages,
        ChatCompletionOptions::assistant_dialog(&profile),
    ))
    .expect("chat response");

    assert_eq!(response, "hello world");
    let body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("request body")).expect("json body");
    assert_eq!(body["stream"], true);
    assert_eq!(body["response_format"]["type"], "json_object");
    server.join().expect("server thread");
}

/// Checks that chat completion retries non streaming when stream has no content.
#[test]
fn chat_completion_retries_non_streaming_when_stream_has_no_content() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind endpoint");
    let address = listener.local_addr().expect("local address");
    let (body_tx, body_rx) = mpsc::channel();
    let server = thread::spawn(move || {
        for attempt in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept request");
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut content_length = 0usize;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("read header");
                if line == "\r\n" || line.is_empty() {
                    break;
                }
                if let Some((name, value)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        content_length = value.trim().parse::<usize>().expect("content length");
                    }
                }
            }
            let mut body = vec![0u8; content_length];
            reader.read_exact(&mut body).expect("read body");
            body_tx.send(String::from_utf8(body).expect("utf8 body")).expect("send body");
            if attempt == 0 {
                let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
                stream.write_all(header.as_bytes()).expect("write header");
                for chunk in [
                    "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\"}}]}\n\n",
                    "data: {\"choices\":[{\"finish_reason\":\"stop\"}]}\n\n",
                    "data: [DONE]\n\n",
                ] {
                    write!(stream, "{:x}\r\n{}\r\n", chunk.len(), chunk).expect("write chunk");
                }
                stream.write_all(b"0\r\n\r\n").expect("finish chunks");
            } else {
                let response = r#"{"choices":[{"finish_reason":"stop","message":{"content":"ok after empty stream"}}]}"#;
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    response.len(),
                    response
                )
                .expect("write response");
            }
        }
    });

    let profile = ModelProfile {
        id: "profile-empty-stream-fallback".to_string(),
        name: "Empty Streaming Fallback Endpoint".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };
    let messages =
        vec![AssistantModelMessage { role: "user".to_string(), content: "ping".to_string() }];

    let response =
        tauri::async_runtime::block_on(send_chat_completion_with_options_and_timeout_detailed(
            &profile,
            &messages,
            ChatCompletionOptions::assistant_dialog(&profile),
            Duration::from_secs(120),
            "Model request timed out",
        ))
        .expect("chat response");

    assert_eq!(response.content, "ok after empty stream");
    assert_eq!(response.transport, "non_streaming");
    assert!(response
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.contains("retried without streaming")));
    let first_body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("first body")).expect("first json body");
    let second_body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("second body")).expect("second json body");
    assert_eq!(first_body["stream"], true);
    assert_eq!(second_body["stream"], false);
    server.join().expect("server thread");
}

/// Checks that chat completion reports streaming transport diagnostics.
#[test]
fn chat_completion_reports_streaming_transport_diagnostics() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind endpoint");
    let address = listener.local_addr().expect("local address");
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).expect("read header");
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = value.trim().parse::<usize>().expect("content length");
                }
            }
        }
        let mut body = vec![0u8; content_length];
        reader.read_exact(&mut body).expect("read body");
        let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
        stream.write_all(header.as_bytes()).expect("write header");
        for chunk in [
            "data: {\"choices\":[{\"delta\":{\"content\":\"streamed\"}}]}\n\n",
            "data: {\"choices\":[{\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n",
        ] {
            write!(stream, "{:x}\r\n{}\r\n", chunk.len(), chunk).expect("write chunk");
        }
        stream.write_all(b"0\r\n\r\n").expect("finish chunks");
    });

    let profile = ModelProfile {
        id: "profile-stream-diagnostics".to_string(),
        name: "Streaming Diagnostics Endpoint".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };
    let messages =
        vec![AssistantModelMessage { role: "user".to_string(), content: "ping".to_string() }];

    let response =
        tauri::async_runtime::block_on(send_chat_completion_with_options_and_timeout_detailed(
            &profile,
            &messages,
            ChatCompletionOptions::assistant_dialog(&profile),
            Duration::from_secs(120),
            "Model request timed out",
        ))
        .expect("chat response");

    assert_eq!(response.content, "streamed");
    assert_eq!(response.transport, "streaming");
    assert!(response.diagnostics.is_empty());
    server.join().expect("server thread");
}

/// Checks that chat completion retries non streaming when stream has no content old wrapper.
#[test]
fn chat_completion_retries_non_streaming_when_stream_has_no_content_old_wrapper() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind endpoint");
    let address = listener.local_addr().expect("local address");
    let server = thread::spawn(move || {
        for attempt in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept request");
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut content_length = 0usize;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("read header");
                if line == "\r\n" || line.is_empty() {
                    break;
                }
                if let Some((name, value)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        content_length = value.trim().parse::<usize>().expect("content length");
                    }
                }
            }
            let mut body = vec![0u8; content_length];
            reader.read_exact(&mut body).expect("read body");
            if attempt == 0 {
                let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
                stream.write_all(header.as_bytes()).expect("write header");
                for chunk in [
                    "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\"}}]}\n\n",
                    "data: {\"choices\":[{\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n",
                ] {
                    write!(stream, "{:x}\r\n{}\r\n", chunk.len(), chunk).expect("write chunk");
                }
                stream.write_all(b"0\r\n\r\n").expect("finish chunks");
            } else {
                let response = r#"{"choices":[{"finish_reason":"stop","message":{"content":"ok after empty stream"}}]}"#;
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    response.len(),
                    response
                )
                .expect("write response");
            }
        }
    });

    let profile = ModelProfile {
        id: "profile-empty-stream-wrapper".to_string(),
        name: "Empty Streaming Wrapper Endpoint".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };
    let messages =
        vec![AssistantModelMessage { role: "user".to_string(), content: "ping".to_string() }];

    let response = tauri::async_runtime::block_on(send_chat_completion_with_options(
        &profile,
        &messages,
        ChatCompletionOptions::assistant_dialog(&profile),
    ))
    .expect("chat response");

    assert_eq!(response, "ok after empty stream");
    server.join().expect("server thread");
}

/// Checks that chat completion falls back when streaming is rejected.
#[test]
fn chat_completion_falls_back_when_streaming_is_rejected() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind endpoint");
    let address = listener.local_addr().expect("local address");
    let (body_tx, body_rx) = mpsc::channel();
    let server = thread::spawn(move || {
        for attempt in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept request");
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut content_length = 0usize;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("read header");
                if line == "\r\n" || line.is_empty() {
                    break;
                }
                if let Some((name, value)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        content_length = value.trim().parse::<usize>().expect("content length");
                    }
                }
            }
            let mut body = vec![0u8; content_length];
            reader.read_exact(&mut body).expect("read body");
            body_tx.send(String::from_utf8(body).expect("utf8 body")).expect("send body");
            if attempt == 0 {
                let response = r#"{"error":"stream is not supported"}"#;
                write!(
                    stream,
                    "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    response.len(),
                    response
                )
                .expect("write bad request");
            } else {
                let response = r#"{"choices":[{"finish_reason":"stop","message":{"content":"ok without stream"}}]}"#;
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    response.len(),
                    response
                )
                .expect("write response");
            }
        }
    });

    let profile = ModelProfile {
        id: "profile-stream-fallback".to_string(),
        name: "Streaming Fallback Endpoint".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };
    let messages =
        vec![AssistantModelMessage { role: "user".to_string(), content: "ping".to_string() }];

    let response = tauri::async_runtime::block_on(send_chat_completion_with_options(
        &profile,
        &messages,
        ChatCompletionOptions::assistant_dialog(&profile),
    ))
    .expect("chat response");

    assert_eq!(response, "ok without stream");
    let first_body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("first body")).expect("first json body");
    let second_body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("second body")).expect("second json body");
    assert_eq!(first_body["stream"], true);
    assert_eq!(second_body["stream"], false);
    server.join().expect("server thread");
}

/// Checks that chat completion falls back when json response format is rejected.
#[test]
fn chat_completion_falls_back_when_json_response_format_is_rejected() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind endpoint");
    let address = listener.local_addr().expect("local address");
    let (body_tx, body_rx) = mpsc::channel();
    let server = thread::spawn(move || {
        for attempt in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept request");
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut content_length = 0usize;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("read header");
                if line == "\r\n" || line.is_empty() {
                    break;
                }
                if let Some((name, value)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        content_length = value.trim().parse::<usize>().expect("content length");
                    }
                }
            }
            let mut body = vec![0u8; content_length];
            reader.read_exact(&mut body).expect("read body");
            body_tx.send(String::from_utf8(body).expect("utf8 body")).expect("send body");
            if attempt == 0 {
                let response = r#"{"error":"unknown field response_format"}"#;
                write!(
                    stream,
                    "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    response.len(),
                    response
                )
                .expect("write bad request");
            } else {
                let response =
                    "data: {\"choices\":[{\"delta\":{\"content\":\"json fallback ok\"}}]}\n\ndata: {\"choices\":[{\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{}",
                    response.len(),
                    response
                )
                .expect("write response");
            }
        }
    });

    let profile = ModelProfile {
        id: "profile-response-format-fallback".to_string(),
        name: "Response Format Fallback Endpoint".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };
    let messages =
        vec![AssistantModelMessage { role: "user".to_string(), content: "ping".to_string() }];

    let response =
        tauri::async_runtime::block_on(send_chat_completion_with_options_and_timeout_detailed(
            &profile,
            &messages,
            ChatCompletionOptions::assistant_dialog(&profile),
            Duration::from_secs(5),
            "timed out",
        ))
        .expect("chat response");

    assert_eq!(response.content, "json fallback ok");
    assert!(response
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.contains("without response_format")));
    let first_body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("first body")).expect("first json body");
    let second_body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("second body")).expect("second json body");
    assert_eq!(first_body["response_format"]["type"], "json_object");
    assert!(second_body.get("response_format").is_none());
    assert_eq!(second_body["stream"], true);
    server.join().expect("server thread");
}

/// Checks that chat completion seed falls back when provider rejects it.
#[test]
fn chat_completion_seed_falls_back_when_provider_rejects_it() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind endpoint");
    let address = listener.local_addr().expect("local address");
    let (body_tx, body_rx) = mpsc::channel();
    let server = thread::spawn(move || {
        for attempt in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept request");
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut content_length = 0usize;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("read header");
                if line == "\r\n" || line.is_empty() {
                    break;
                }
                if let Some((name, value)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        content_length = value.trim().parse::<usize>().expect("content length");
                    }
                }
            }
            let mut body = vec![0u8; content_length];
            reader.read_exact(&mut body).expect("read body");
            body_tx.send(String::from_utf8(body).expect("utf8 body")).expect("send body");
            if attempt == 0 {
                let response = r#"{"error":"unsupported seed"}"#;
                write!(
                    stream,
                    "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    response.len(),
                    response
                )
                .expect("write bad request");
            } else {
                let response = r#"{"choices":[{"finish_reason":"stop","message":{"content":"ok after fallback"}}]}"#;
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    response.len(),
                    response
                )
                .expect("write response");
            }
        }
    });

    let profile = ModelProfile {
        id: "profile-seed-fallback".to_string(),
        name: "Seed Fallback Endpoint".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };
    let messages =
        vec![AssistantModelMessage { role: "user".to_string(), content: "ping".to_string() }];

    let response = tauri::async_runtime::block_on(send_chat_completion_with_options(
        &profile,
        &messages,
        ChatCompletionOptions::deterministic_analysis(),
    ))
    .expect("chat response");

    assert_eq!(response, "ok after fallback");
    let first_body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("first body")).expect("first json body");
    let second_body: serde_json::Value =
        serde_json::from_str(&body_rx.recv().expect("second body")).expect("second json body");
    assert_eq!(first_body["seed"], 42);
    assert_eq!(first_body["stream"], true);
    assert!(second_body.get("seed").is_none());
    assert_eq!(second_body["temperature"], 0.0);
    assert_eq!(second_body["top_p"], 1.0);
    assert_eq!(second_body["max_tokens"], 4096);
    assert_eq!(second_body["stream"], true);
    server.join().expect("server thread");
}
