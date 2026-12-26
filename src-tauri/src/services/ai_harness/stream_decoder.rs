//! Decode bounded OpenAI-compatible responses without treating a partial answer as complete.
use crate::models::harness_execution::TokenUsage;
use serde_json::Value;

/// Only terminally complete responses can be interpreted as proposals.
#[derive(Debug, Default)]
pub struct Decoded {
    pub content: String,
    pub usage: TokenUsage,
}

/// Usage may arrive on a separate event after the final text delta.
fn observe_usage(usage: &mut TokenUsage, frame: &Value) {
    if let Some(n) = frame["usage"]["prompt_tokens"].as_u64() {
        usage.input_tokens = Some(n);
    }
    if let Some(n) = frame["usage"]["completion_tokens"].as_u64() {
        usage.output_tokens = Some(n);
    }
}

/// Only a provider-confirmed stop permits successful completion.
fn interpret(choice: &Value, streamed: bool) -> Result<(&str, bool), String> {
    let part = if streamed && choice.get("delta").is_some() {
        &choice["delta"]
    } else {
        &choice["message"]
    };
    let reason = &choice["finish_reason"];
    if reason == "length" {
        return Err("truncated".into());
    }
    if reason == "content_filter" || !part["refusal"].is_null() {
        return Err("refused".into());
    }
    if !part["tool_calls"].is_null()
        || !part["function_call"].is_null()
        || (!reason.is_null() && reason != "stop")
    {
        return Err("unknown_completion".into());
    }
    if !streamed && reason != "stop" {
        return Err("unknown_completion".into());
    }
    if !part.is_object() && !(streamed && part.is_null() && reason == "stop") {
        return Err("invalid_response".into());
    }
    let text = match &part["content"] {
        Value::String(text) => text.as_str(),
        Value::Null if streamed => "",
        _ => return Err("invalid_response".into()),
    };
    Ok((text, reason == "stop"))
}

/// Decode the complete body only after the transport enforces the byte ceiling.
pub fn decode_json(bytes: &[u8], max_bytes: usize) -> Result<Decoded, String> {
    if bytes.len() > max_bytes {
        return Err("response_too_large".into());
    }
    let frame: Value = serde_json::from_slice(bytes).map_err(|_| "invalid_response")?;
    let choices = frame["choices"].as_array().ok_or("invalid_response")?;
    if choices.len() != 1 {
        return Err("invalid_response".into());
    }
    let (content, _) = interpret(&choices[0], false)?;
    if content.trim().is_empty() {
        return Err("empty_completion".into());
    }
    let mut usage = TokenUsage::default();
    observe_usage(&mut usage, &frame);
    Ok(Decoded { content: content.to_owned(), usage })
}

/// Split lines at the byte level. A fragment can end inside a character or CRLF.
pub struct StreamDecoder {
    remaining: usize,
    line: Vec<u8>,
    data: String,
    after_cr: bool,
    stopped: bool,
    done: bool,
    displayable: Option<bool>,
    reply: Decoded,
    failed: Option<String>,
}
impl StreamDecoder {
    /// Each attempt gets a fresh byte ceiling and independent termination evidence.
    pub fn new(max_bytes: usize) -> Self {
        Self {
            remaining: max_bytes,
            line: vec![],
            data: String::new(),
            after_cr: false,
            stopped: false,
            done: false,
            displayable: None,
            reply: Decoded::default(),
            failed: None,
        }
    }
    /// Return only visible text. A terminal error permanently invalidates this attempt.
    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<String>, String> {
        if let Some(err) = &self.failed {
            return Err(err.clone());
        }
        let outcome = self.consume(chunk);
        if let Err(err) = &outcome {
            self.failed = Some(err.clone())
        }
        outcome
    }
    /// Process each byte exactly once, including when a provider fragments every character.
    fn consume(&mut self, chunk: &[u8]) -> Result<Vec<String>, String> {
        self.remaining = self.remaining.checked_sub(chunk.len()).ok_or("response_too_large")?;
        let mut visible = vec![];
        for &b in chunk {
            let cr = std::mem::replace(&mut self.after_cr, b == b'\r');
            if cr && b == b'\n' {
                continue;
            }
            if b != b'\n' && b != b'\r' {
                self.line.push(b);
                continue;
            }
            if self.line.is_empty() {
                if !self.data.is_empty() {
                    self.event(&mut visible)?;
                }
            } else {
                let line = std::str::from_utf8(&self.line).map_err(|_| "invalid_response")?;
                if let Some(data) = line.strip_prefix("data:") {
                    if self.done {
                        return Err("invalid_response".into());
                    }
                    self.data.push_str(data.strip_prefix(' ').unwrap_or(data));
                    self.data.push('\n');
                }
                self.line.clear();
            }
        }
        Ok(visible)
    }
    /// Join all data lines in one SSE frame before parsing. Never emit tool or reasoning data.
    fn event(&mut self, visible: &mut Vec<String>) -> Result<(), String> {
        let data = std::mem::take(&mut self.data);
        if data.trim() == "[DONE]" {
            self.done = true;
            return Ok(());
        }
        let frame: Value = serde_json::from_str(&data).map_err(|_| "invalid_response")?;
        observe_usage(&mut self.reply.usage, &frame);
        let choices = frame["choices"].as_array().ok_or("invalid_response")?;
        if choices.is_empty() && frame["usage"].is_object() {
            return Ok(());
        }
        if choices.len() != 1 {
            return Err("invalid_response".into());
        }
        let (text, stop) = interpret(&choices[0], true)?;
        if self.stopped {
            return Err("invalid_response".into());
        }
        self.stopped = stop;
        self.reply.content.push_str(text);
        // JSON, fenced output and tagged content stay buffered for the workflow parser.
        // Delay leading whitespace until the representation is known.
        if self.displayable.is_none() {
            if let Some(first) = text.trim_start().chars().next() {
                self.displayable = Some(!matches!(first, '{' | '[' | '<' | '`'));
                if self.displayable == Some(true) {
                    visible.push(self.reply.content.clone());
                }
            }
        } else if self.displayable == Some(true) && !text.is_empty() {
            visible.push(text.to_owned());
        }
        Ok(())
    }

    /// EOF alone cannot establish success. A length stop or prior error always wins.
    pub fn finish(self) -> Result<Decoded, String> {
        if let Some(err) = self.failed {
            return Err(err);
        }
        if !self.done || !self.line.is_empty() || !self.data.is_empty() {
            return Err("interrupted".into());
        }
        if !self.stopped {
            return Err("unknown_completion".into());
        }
        if self.reply.content.trim().is_empty() {
            return Err("empty_completion".into());
        }
        Ok(self.reply)
    }
}
