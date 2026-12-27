// Implements backend service logic for Ai. Service modules own business rules so command
// handlers remain small and predictable.
use reqwest::Client;
use serde_json::Value;

/// Probes a llama-compatible endpoint and returns the raw health payload.
pub async fn test_llama_connection(url: &str) -> Result<Value, String> {
    crate::services::settings::require_model_access()?;
    let client = Client::builder()
        .retry(reqwest::retry::never())
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "Could not initialize health check.")?;
    let health_url = format!("{}/health", url);

    let res = client
        .get(&health_url)
        .send()
        .await
        .map_err(|_| "Model health check failed. Verify the endpoint and connection.")?;

    if res.status().is_success() {
        let json = res.json::<Value>().await.unwrap_or(serde_json::json!({"status": "ok"}));
        Ok(json)
    } else {
        Err(format!("Server returned error status code: {}", res.status()))
    }
}
