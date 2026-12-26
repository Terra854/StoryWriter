// Exercises the Model Connection Profiles backend feature through its command contracts and service tests.
/// Includes command-contract tests for Model Connection Profiles.
#[path = "command_contracts/model_connection_profiles_contract.rs"]
mod model_connection_profiles_contract;

/// Includes parser recovery tests for Model Connection Profiles.
#[path = "ai_harness/model_connection_profiles_parser.rs"]
mod model_connection_profiles_parser;

/// Includes service-level tests for Model Connection Profiles.
#[path = "ai_harness/model_connection_profiles_service.rs"]
mod model_connection_profiles_service;

/// Exercises protected storage using a disposable vault, never the host's credential store.
mod protected_storage {
    use std::{collections::HashMap, fs, path::Path, sync::Mutex};
    use storytelling_ai_canvas_lib::models::ai_harness_model_connection_profiles::SaveModelProfileRequest;
    use storytelling_ai_canvas_lib::services::ai_harness::{
        credentials::{CredentialAction, SessionVault, Vault},
        model_connection_profiles::{profiles_path, ProfileStore},
    };

    /// Can simulate an inaccessible backend or a write that did not survive verification.
    #[derive(Default)]
    struct FakeVault {
        entries: Mutex<HashMap<String, String>>,
        unavailable: bool,
        bad_read: bool,
    }

    impl Vault for FakeVault {
        fn put(&self, key: &str, value: &str) -> Result<(), String> {
            if self.unavailable {
                return Err("locked".into());
            }
            self.entries.lock().unwrap().insert(key.into(), value.into());
            Ok(())
        }
        fn get(&self, key: &str) -> Result<Option<String>, String> {
            if self.bad_read {
                return Ok(Some("wrong".into()));
            }
            Ok(self.entries.lock().unwrap().get(key).cloned())
        }
        fn remove(&self, key: &str) -> Result<(), String> {
            self.entries.lock().unwrap().remove(key);
            Ok(())
        }
    }

    /// Isolate every migration and assertion to a unique app-data directory.
    fn prepare_legacy(root: &Path) -> String {
        let serialized = serde_json::json!({"active_profile_id":"test","profiles":[request(Some("legacy-secret")).profile]}).to_string();
        let path = profiles_path(root);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &serialized).unwrap();
        serialized
    }

    /// Construct existing-profile edits without ever reading a stored secret back into a draft.
    fn request(key: Option<&str>) -> SaveModelProfileRequest {
        serde_json::from_value(serde_json::json!({"make_active":true,"profile":{
            "id":"test", "name":"Protected", "model_service_address":"http://localhost:1111/v1",
            "model_name":"simulated", "request_mode":"chat", "context_limit":4096, "api_key":key
        }}))
        .unwrap()
    }

    /// A failed read-back cannot authorize rewriting the only recoverable source.
    #[test]
    fn migration_rollback_and_session_override() {
        let root = tempfile::tempdir().unwrap();
        let before = prepare_legacy(root.path());
        let native = FakeVault { bad_read: true, ..Default::default() };
        let session = SessionVault::default();
        let store = ProfileStore::new(root.path(), &native, &session);
        let pending = store.list().unwrap();
        assert_eq!(
            pending.active_profile.as_ref().unwrap().credential_storage,
            "migration_pending"
        );
        assert!(!serde_json::to_string(&pending).unwrap().contains("legacy-secret"));
        assert!(store.save(request(None), CredentialAction::Keep, false).is_err());
        assert!(store.delete("test").is_err(), "An unresolved credential must retain its source");
        assert_eq!(fs::read_to_string(profiles_path(root.path())).unwrap(), before);
        assert!(native.entries.lock().unwrap().is_empty());
        store.save(request(Some("session-secret")), CredentialAction::Replace, true).unwrap();
        assert_eq!(store.resolve("test").unwrap().api_key.as_deref(), Some("session-secret"));
        assert_eq!(fs::read_to_string(profiles_path(root.path())).unwrap(), before);
    }

    /// Neither new drafts nor legacy files may expose secrets hidden in a URL.
    #[test]
    fn embedded_credentials_are_refused_before_projection_or_migration() {
        let root = tempfile::tempdir().unwrap();
        let native = FakeVault::default();
        let session = SessionVault::default();
        let store = ProfileStore::new(root.path(), &native, &session);
        for endpoint in [
            "https://private@example.invalid/v1",
            "https://user:private@example.invalid/v1",
            "https://example.invalid/v1?key=private",
            "https://example.invalid/v1#private",
        ] {
            let mut draft = request(None);
            draft.profile.model_service_address = endpoint.into();
            let save_error = store.save(draft, CredentialAction::Keep, false).unwrap_err();
            assert!(!save_error.contains("private"));
            let before = prepare_legacy(root.path()).replace("http://localhost:1111/v1", endpoint);
            fs::write(profiles_path(root.path()), &before).unwrap();
            let error = store.list().unwrap_err();
            assert!(!error.contains("private"));
            assert_eq!(fs::read_to_string(profiles_path(root.path())).unwrap(), before);
            assert!(native.entries.lock().unwrap().is_empty());
        }
    }

    /// Replacing a verified secret rotates its account and never leaks through public profiles.
    #[test]
    fn migrate_replace_keep_clear_and_reject_forwarding() {
        let root = tempfile::tempdir().unwrap();
        prepare_legacy(root.path());
        let native = FakeVault::default();
        let session = SessionVault::default();
        let store = ProfileStore::new(root.path(), &native, &session);
        let listed = store.list().unwrap();
        assert_eq!(listed.active_profile.as_ref().unwrap().credential_storage, "native");
        let public = serde_json::to_string(&listed).unwrap();
        assert!(!public.contains("legacy-secret") && !public.contains("api_key"));
        assert_eq!(store.resolve("test").unwrap().api_key.as_deref(), Some("legacy-secret"));
        assert!(!fs::read_to_string(profiles_path(root.path())).unwrap().contains("legacy-secret"));
        store.save(request(Some("new-secret")), CredentialAction::Replace, false).unwrap();
        store.save(request(None), CredentialAction::Keep, false).unwrap();
        assert_eq!(native.entries.lock().unwrap().len(), 1);
        assert_eq!(store.resolve("test").unwrap().api_key.as_deref(), Some("new-secret"));
        assert!(store.save(request(Some("stray-key")), CredentialAction::Keep, false).is_err());
        let mut changed = request(None);
        changed.profile.model_service_address = "https://elsewhere.invalid/v1".into();
        assert!(store.save(changed, CredentialAction::Keep, false).is_err());
        store.save(request(None), CredentialAction::Clear, false).unwrap();
        assert!(store.resolve("test").unwrap().api_key.is_none());
        assert!(native.entries.lock().unwrap().is_empty());
        assert!(!fs::read_to_string(profiles_path(root.path())).unwrap().contains("new-secret"));
    }

    /// Unavailable protected storage must degrade visibly to memory and expire with the session.
    #[test]
    fn unavailable_native_backend_never_saves_session_secret() {
        let root = tempfile::tempdir().unwrap();
        let native = FakeVault { unavailable: true, ..Default::default() };
        let session = SessionVault::default();
        let store = ProfileStore::new(root.path(), &native, &session);
        let saved =
            store.save(request(Some("memory-secret")), CredentialAction::Replace, false).unwrap();
        assert_eq!(saved.active_profile.as_ref().unwrap().credential_storage, "session");
        assert_eq!(store.resolve("test").unwrap().api_key.as_deref(), Some("memory-secret"));
        assert!(!fs::read_to_string(profiles_path(root.path())).unwrap().contains("memory-secret"));
        let restarted_session = SessionVault::default();
        let restarted = ProfileStore::new(root.path(), &native, &restarted_session);
        assert!(restarted.resolve("test").is_err());
        assert_eq!(
            restarted.list().unwrap().active_profile.unwrap().credential_storage,
            "unavailable"
        );
    }
}

/// Manual, opt-in desktop walkthrough. Uses only a new application root, generated key
/// and UUID profile. No profile or credential is ever read from the author's store.
#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
#[test]
#[ignore = "manual disposable native vault trial, requires STORYWRITER_MANUAL_VAULT=disposable"]
fn manual_native_credential_round_trip() {
    use sha2::{Digest, Sha256};
    use std::{fs, path::PathBuf};
    use storytelling_ai_canvas_lib::models::ai_harness_model_connection_profiles::{
        DeleteModelProfileRequest, SaveModelProfileRequest,
    };
    use storytelling_ai_canvas_lib::services::ai_harness::model_connection_profiles::{
        delete_model_profile_in, list_model_profiles_in, model_profile_by_id_in, profiles_path,
        save_model_profile_in,
    };
    use uuid::Uuid;

    assert_eq!(std::env::var("STORYWRITER_MANUAL_VAULT").as_deref(), Ok("disposable"));

    /// Clean up on assertion failure as well as success. No ambient app data path is used.
    struct Cleanup {
        root: PathBuf,
        profile: String,
        account: Option<keyring::Entry>,
    }
    impl Drop for Cleanup {
        fn drop(&mut self) {
            if profiles_path(&self.root).is_file() {
                let _ = delete_model_profile_in(
                    &self.root,
                    DeleteModelProfileRequest { profile_id: self.profile.clone() },
                );
            }
            if let Some(entry) = &self.account {
                if let Err(error) = entry.delete_credential() {
                    if !matches!(error, keyring::Error::NoEntry) {
                        eprintln!("Could not confirm cleanup of the disposable vault entry.");
                    }
                }
            }
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let profile = format!("manual-{}", Uuid::new_v4());
    let secret = format!("disposable-{}", Uuid::new_v4());
    let mut cleanup =
        Cleanup { root: dir.path().to_owned(), profile: profile.clone(), account: None };
    let endpoint = "https://never-contact.invalid/v1";
    let model = "offline-vault-check";
    let request: SaveModelProfileRequest = serde_json::from_value(serde_json::json!({
        "make_active": true, "profile": {
            "id": profile, "name": "Disposable vault check", "model_service_address": endpoint,
            "model_name": model, "request_mode":"chat", "context_limit":4096, "api_key":secret
        }
    }))
    .unwrap();
    let saved = save_model_profile_in(dir.path(), request).unwrap();
    let public = serde_json::to_string(&saved).unwrap();
    let bytes = fs::read_to_string(profiles_path(dir.path())).unwrap();
    assert!(!bytes.contains(&secret) && !public.contains(&secret));
    assert!(!bytes.contains("api_key") && !public.contains("api_key"));
    let visible = list_model_profiles_in(dir.path()).unwrap().active_profile.unwrap();
    assert_eq!(
        visible.credential_storage, "native",
        "No protected store available. Session fallback is not evidence of native persistence."
    );

    // Verify a fresh OS entry handle independently of application memory. Restrict the
    // account calculation to the UUID created above and the record from our temporary root.
    let metadata: serde_json::Value = serde_json::from_str(&bytes).unwrap();
    let generation =
        Uuid::parse_str(metadata["credentials"][&profile]["generation"].as_str().unwrap()).unwrap();
    let identity = serde_json::to_vec(&(&profile, endpoint, model, generation)).unwrap();
    let account = format!("{:x}", Sha256::digest(identity));
    cleanup.account = Some(keyring::Entry::new("StoryWriter.ModelProfiles", &account).unwrap());
    let entry = cleanup.account.as_ref().unwrap();
    assert!(entry.get_password().is_ok_and(|value| value == secret), "Native read-back failed");
    let resolved = model_profile_by_id_in(dir.path(), &profile).unwrap();
    assert!(resolved.api_key.as_deref() == Some(secret.as_str()));
    let deleted =
        delete_model_profile_in(dir.path(), DeleteModelProfileRequest { profile_id: profile })
            .unwrap();
    assert!(deleted.profiles.is_empty());
    assert!(
        matches!(entry.get_password(), Err(keyring::Error::NoEntry)),
        "The disposable native entry still exists."
    );
    cleanup.account = None;
}
