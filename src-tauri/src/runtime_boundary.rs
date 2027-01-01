//! Keep desktop navigation on the workspace origin. Network model access goes
//! through the native approval workflow, never through the renderer.
use tauri::{plugin::TauriPlugin, Runtime, Url};

/// Match parsed origins exactly. Windows WebView2 maps the default Tauri scheme
/// to a local HTTP origin. Linux and macOS keep the native application scheme.
fn workspace_url(url: &Url, development: bool, windows: bool) -> bool {
    if !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    let origin = (url.scheme(), url.host_str(), url.port());
    if development {
        origin == ("http", Some("localhost"), Some(1420))
    } else if windows {
        origin == ("http", Some("tauri.localhost"), None)
    } else {
        origin == ("tauri", Some("localhost"), None)
    }
}

/// Use Tauri's actual asset mode. A packaged debug build still serves local
/// assets and must not inherit permission to navigate to the development host.
pub(crate) fn navigation_guard<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new("workspace-navigation")
        .on_navigation(|webview, url| {
            webview.label() == "main" && workspace_url(url, tauri::is_dev(), cfg!(windows))
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    /// Test both desktop transports without running a webview or contacting any URL.
    #[test]
    fn workspace_origins_are_distinct_from_development() {
        let dev: Url = "http://localhost:1420/".parse().unwrap();
        for windows in [true, false] {
            assert!(workspace_url(&dev, true, windows));
            assert!(!workspace_url(&dev, false, windows));
            let local: Url = if windows {
                "http://tauri.localhost/index.html#home"
            } else {
                "tauri://localhost/index.html#home"
            }
            .parse()
            .unwrap();
            assert!(workspace_url(&local, false, windows));
            assert!(!workspace_url(&local, false, !windows));
            assert!(!workspace_url(&local, true, windows));
            for outside in [
                "https://example.invalid/",
                "https://tauri.localhost/",
                "http://tauri.localhost:4300/",
                "http://user@tauri.localhost/",
                "tauri://localhost:1420/",
                "tauri://localhost.example.invalid/",
                "http://localhost:1421/",
                "file:///document",
                "data:text/plain,document",
                "about:blank",
            ] {
                let url = outside.parse().unwrap();
                assert!(!workspace_url(&url, false, windows));
                assert!(!workspace_url(&url, true, windows));
            }
        }
    }

    /// Packaged script and IPC origins must stay local. Inline styles support
    /// React and CodeMirror, and local workers include PDF review and craft analysis.
    #[test]
    fn release_policy_preserves_local_assets_and_native_ipc() {
        let config: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let policy = config["app"]["security"]["csp"].as_str().unwrap();
        let directives: Vec<_> = policy.split(';').map(str::trim).collect();
        for required in [
            "default-src 'self'",
            "script-src 'self'",
            "connect-src 'self' ipc: http://ipc.localhost",
            "worker-src 'self' blob:",
            "style-src 'self' 'unsafe-inline'",
            "object-src 'none'",
            "frame-src 'none'",
            "base-uri 'none'",
            "form-action 'none'",
        ] {
            assert!(directives.contains(&required), "Missing {required}");
        }
        assert!(!policy.contains("unsafe-eval"));
        assert!(!policy.contains("localhost:1420"));
        assert!(!policy.contains('*'));
        assert_eq!(config["app"]["windows"].as_array().unwrap().len(), 1);
        assert_eq!(config["build"]["devUrl"], "http://localhost:1420");
    }

    /// The window needs progress/close listeners and file pickers. Operator
    /// commands remain callable from Rust tests and the separate CLI only.
    #[test]
    fn main_capability_is_limited_to_workspace_operations() {
        let capability: Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        assert_eq!(capability["windows"], json!(["main"]));
        assert!(capability.get("remote").is_none());
        assert_eq!(
            capability["permissions"],
            json!([
                "core:event:allow-listen",
                "core:event:allow-unlisten",
                "core:window:allow-destroy",
                "dialog:allow-open",
                "dialog:allow-save"
            ])
        );
        let shell = include_str!("lib.rs");
        // The live shell builds its own command state and reads versioned world entries.
        for retired in [
            "cmd::stress",
            "cmd::ai::test_llama_connection_cmd",
            "cmd::file::save_chapter",
            "cmd::project::load_all_lore",
            "cmd::app_shell_working_menu_bar",
        ] {
            assert!(!shell.contains(retired), "Unexpected desktop registration {retired}");
        }
        assert!(shell.contains("runtime_boundary::navigation_guard()"));
        assert!(
            shell.contains("cmd::document_store_edit_manuscript_text::dispatch_manuscript_edit")
        );
    }
}
