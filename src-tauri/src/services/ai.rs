// Implements backend service logic for Ai. Service modules own business rules so command
// handlers remain small and predictable.
use reqwest::Client;
use serde_json::Value;

/// Probes a llama-compatible endpoint and returns the raw health payload.
pub async fn test_llama_connection(url: &str) -> Result<Value, String> {
    let client = Client::new();
    let health_url = format!("{}/health", url);

    let res = client
        .get(&health_url)
        .send()
        .await
        .map_err(|e| format!("Failed to connect to {}: {}", health_url, e))?;

    if res.status().is_success() {
        let json = res.json::<Value>().await.unwrap_or(serde_json::json!({"status": "ok"}));
        Ok(json)
    } else {
        Err(format!("Server returned error status code: {}", res.status()))
    }
}
