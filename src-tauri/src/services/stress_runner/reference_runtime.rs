//! Check an explicitly selected llama.cpp endpoint against local trusted evidence.
//! This module only reads metadata. No prompt or credential is sent here.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs::File, path::Path, time::Duration};

/// Identity supplied by the operator independently of the service and scenario.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReferenceManifest {
    pub schema_version: u32,
    pub runtime: String,
    pub build_info: String,
    pub base_url: String,
    pub model_alias: String,
    pub repository: String,
    pub revision: String,
    pub quantization: String,
    pub filename: String,
    pub sha256: String,
    pub total_slots: usize,
    pub context_per_slot: usize,
}

/// Only expose the failing field, never an absolute path or server response.
fn require(matches: bool, field: &str) -> Result<(), String> {
    if matches {
        Ok(())
    } else {
        Err(format!("runtime_mismatch: {field}"))
    }
}
impl ReferenceManifest {
    /// Check the locally selected file before contacting the approved loopback origin.
    pub fn verify_local(
        &self,
        base: &str,
        profile_base: &str,
        alias: &str,
        weights: &Path,
    ) -> Result<(), String> {
        require(self.schema_version == 1 && self.runtime == "llama.cpp", "schema_version")?;
        let url = reqwest::Url::parse(base).map_err(|_| "runtime_mismatch: base_url")?;
        let normalize = |s: &str| s.trim_end_matches('/').to_owned();
        require(
            matches!(url.scheme(), "http" | "https")
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none()
                && url.path().trim_end_matches('/') == "/v1"
                && matches!(url.host_str(), Some("127.0.0.1" | "[::1]"))
                && normalize(base) == normalize(&self.base_url)
                && normalize(profile_base) == normalize(base),
            "base_url",
        )?;
        require(!alias.trim().is_empty() && self.model_alias == alias, "model_alias")?;
        require(self.total_slots > 0 && self.context_per_slot > 0, "capacity")?;
        require(
            [&self.build_info, &self.repository, &self.quantization]
                .iter()
                .all(|s| !s.trim().is_empty())
                && self.revision.len() == 40
                && self.revision.bytes().all(|b| b.is_ascii_hexdigit()),
            "revision",
        )?;
        require(
            self.sha256.len() == 64 && self.sha256.bytes().all(|b| b.is_ascii_hexdigit()),
            "sha256",
        )?;
        require(
            !self.filename.contains(['/', '\\'])
                && weights.file_name().and_then(|s| s.to_str()) == Some(self.filename.as_str())
                && weights.is_file(),
            "filename",
        )?;
        let mut file = File::open(weights).map_err(|_| "runtime_mismatch: model_file")?;
        let mut hash = Sha256::new();
        std::io::copy(&mut file, &mut hash).map_err(|_| "runtime_mismatch: model_file")?;
        require(format!("{:x}", hash.finalize()).eq_ignore_ascii_case(&self.sha256), "sha256")
    }

    /// Compare server-reported strings without opening a server-supplied path.
    pub fn verify_server(
        &self,
        weights: &Path,
        models: &Value,
        props: &Value,
    ) -> Result<(), String> {
        require(
            models["data"]
                .as_array()
                .is_some_and(|list| list.iter().any(|row| row["id"] == self.model_alias)),
            "models",
        )?;
        require(props["model_alias"] == self.model_alias, "model_alias")?;
        require(props["build_info"] == self.build_info, "build_info")?;
        require(
            props["model_path"].as_str().is_some_and(|s| Path::new(s) == weights),
            "model_path",
        )?;
        require(props["total_slots"].as_u64() == Some(self.total_slots as u64), "total_slots")?;
        require(
            props["default_generation_settings"]["n_ctx"].as_u64()
                == Some(self.context_per_slot as u64),
            "context_per_slot",
        )
    }
}

/// Read bounded JSON from the approved origin, without following redirects or system proxies.
async fn metadata(client: &reqwest::Client, url: String) -> Result<Value, String> {
    let mut response = client.get(url).send().await.map_err(|_| "runtime_mismatch: unavailable")?;
    require(response.status().is_success(), "metadata")?;
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "runtime_mismatch: metadata")? {
        require(data.len().saturating_add(chunk.len()) <= 2 * 1024 * 1024, "metadata_size")?;
        data.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&data).map_err(|_| "runtime_mismatch: metadata".into())
}

/// Only the explicit reference mode may call this. Hashing gigabyte weights must not stall Tauri.
pub async fn verify_reference(
    base: &str,
    profile_base: &str,
    alias: &str,
    manifest: &Path,
    weights: &Path,
) -> Result<ReferenceManifest, String> {
    verify_counted(base, profile_base, alias, manifest, weights, &mut 0).await
}

/// Count only attempted metadata contacts. Failed local checks have no network cost.
pub(super) async fn verify_counted(
    base: &str,
    profile_base: &str,
    alias: &str,
    manifest: &Path,
    weights: &Path,
    contacts: &mut u64,
) -> Result<ReferenceManifest, String> {
    let path = manifest.to_owned();
    let weights = std::path::absolute(weights).map_err(|_| "runtime_mismatch: model_file")?;
    let file = weights.clone();
    let (approved, profile, model) = (base.to_owned(), profile_base.to_owned(), alias.to_owned());
    let m = tokio::task::spawn_blocking(move || {
        let file_handle = File::open(path).map_err(|_| "runtime_mismatch: manifest")?;
        let meta = file_handle.metadata().map_err(|_| "runtime_mismatch: manifest")?;
        require(meta.is_file() && meta.len() <= 65536, "manifest")?;
        let manifest: ReferenceManifest =
            serde_json::from_reader(std::io::Read::take(file_handle, 65536))
                .map_err(|_| "runtime_mismatch: manifest")?;
        manifest.verify_local(&approved, &profile, &model, &file)?;
        Ok::<_, String>(manifest)
    })
    .await
    .map_err(|_| "runtime_mismatch: local_check")??;
    let client = reqwest::Client::builder()
        .no_proxy()
        .retry(reqwest::retry::never())
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|_| "runtime_mismatch: client")?;
    let base = base.trim_end_matches('/');
    // Local-only covers loopback too. Count only attempts that pass the privacy gate.
    crate::services::settings::require_model_access()?;
    *contacts += 1;
    let models = metadata(&client, format!("{base}/models")).await?;
    crate::services::settings::require_model_access()?;
    *contacts += 1;
    let props = metadata(&client, format!("{}/props", base.trim_end_matches("/v1"))).await?;
    m.verify_server(&weights, &models, &props)?;
    Ok(m)
}
