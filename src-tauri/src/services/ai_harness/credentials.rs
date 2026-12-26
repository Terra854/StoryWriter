//! Protect profile credentials behind a native backend or an explicitly transient session.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::models::model_profile::ModelProfile;

/// Only an explicit replacement may carry a nonempty new key.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CredentialAction {
    Keep,
    Replace,
    Clear,
}

/// The adapter never forwards native errors, which may include account identifiers.
pub trait Vault: Send + Sync {
    /// Stage a credential at a freshly allocated location.
    fn put(&self, key: &str, value: &str) -> Result<(), String>;
    /// Return None only when the entry is genuinely absent.
    fn get(&self, key: &str) -> Result<Option<String>, String>;
    /// Discard a staged or superseded version.
    fn remove(&self, key: &str) -> Result<(), String>;
}

/// A session override becomes unusable after process exit. It cannot prove migration.
#[derive(Default)]
pub struct SessionVault(Mutex<HashMap<String, String>>);

impl Vault for SessionVault {
    fn put(&self, key: &str, value: &str) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|_| "Session API keys unavailable.")?
            .insert(key.into(), value.into());
        Ok(())
    }
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.0.lock().map_err(|_| "Session API keys unavailable.")?.get(key).cloned())
    }
    fn remove(&self, key: &str) -> Result<(), String> {
        self.0.lock().map_err(|_| "Session API keys unavailable.")?.remove(key);
        Ok(())
    }
}

/// A process owns exactly one transient store shared by the window command adapters.
pub(super) static SESSION: LazyLock<SessionVault> = LazyLock::new(SessionVault::default);
/// Desktop-specific keyring features are selected by Cargo for each supported platform.
pub(super) struct NativeVault;

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
impl NativeVault {
    /// Use one application namespace and opaque per-destination version identifiers.
    fn entry(key: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new("StoryWriter.ModelProfiles", key)
            .map_err(|_| "Secure API key storage unavailable.".into())
    }
}
#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
impl Vault for NativeVault {
    fn put(&self, key: &str, value: &str) -> Result<(), String> {
        Self::entry(key)?.set_password(value).map_err(|_| "Secure API key storage unavailable.".into())
    }
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        match Self::entry(key)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err("Secure API key storage unavailable.".into()),
        }
    }
    fn remove(&self, key: &str) -> Result<(), String> {
        match Self::entry(key)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err("Could not remove the saved API key from secure storage.".into()),
        }
    }
}

// Unconfigured platforms must never mistake a mock backend for durable protected storage.
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
impl Vault for NativeVault {
    fn put(&self, _: &str, _: &str) -> Result<(), String> {
        Err("Secure API key storage unavailable.".into())
    }
    fn get(&self, _: &str) -> Result<Option<String>, String> {
        Err("Secure API key storage unavailable.".into())
    }
    fn remove(&self, _: &str) -> Result<(), String> {
        Err("Secure API key storage unavailable.".into())
    }
}

/// Persist only a generation and storage class. Recomputing the account binds reads to the host.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Binding {
    generation: Uuid,
    pub session: bool,
}

impl Binding {
    /// Scope even a copied profile reference to its original destination and model.
    pub fn account(&self, profile: &ModelProfile) -> String {
        let identity = serde_json::to_vec(&(
            &profile.id,
            &profile.model_service_address,
            &profile.model_name,
            self.generation,
        ))
        .expect("string tuple serializes");
        format!("{:x}", Sha256::digest(identity))
    }

    /// Session overrides of unresolved legacy profiles cannot update the original file.
    pub fn pending() -> Self {
        Self { generation: Uuid::nil(), session: true }
    }

    /// Verify every write. Never rotate the old reference before the new value is durable.
    pub fn stage(
        profile: &ModelProfile,
        key: &str,
        native: &dyn Vault,
        session: &SessionVault,
        session_only: bool,
        allow_fallback: bool,
    ) -> Result<Self, String> {
        let mut binding = Self { generation: Uuid::new_v4(), session: session_only };
        let account = binding.account(profile);
        if !session_only {
            if native.put(&account, key).is_ok() {
                if native.get(&account).ok().flatten().as_deref() == Some(key) {
                    return Ok(binding);
                }
                native.remove(&account)?;
                return Err("Could not verify the saved API key.".into());
            }
            if !allow_fallback {
                return Err("Secure API key storage unavailable.".into());
            }
            binding.session = true;
        }
        session.put(&account, key)?;
        Ok(binding)
    }
}
