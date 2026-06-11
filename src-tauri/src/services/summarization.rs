// Implements backend service logic for Summarization. Service modules own business rules so
// command handlers remain small and predictable.
pub fn summarize_segment(text: &str) -> String {
    // In a full implementation, this calls llama.cpp with a summarization prompt
    // This allows the harness to 'forget' details but 'remember' the gist.
    format!("SUMMARY: {}", &text[..std::cmp::min(text.len(), 100)])
}

/// Implements the compress history operation for Summarization.
pub fn compress_history(chapters: Vec<String>) -> String {
    chapters.iter().map(|c| summarize_segment(c)).collect::<Vec<_>>().join("\n")
}
