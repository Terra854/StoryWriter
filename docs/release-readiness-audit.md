# Desktop release readiness audit

## Baseline

Reviewed source, installed CLI schema and local artifacts at c2ae110. The source gate passed on Windows with Node 22.14, npm 11.18, Rust 1.99 and an explicit Chrome path. The existing Windows executable and the browser bridge are separate evidence. Neither demonstrates that a user can install or upgrade a package. The Windows CLI lists NSIS and MSI, while the repository requested only deb. Ubuntu under WSL had dpkg-deb but lacked Cargo and WebKitGTK development files. No prior tracked packaging workflow or release tag established an installer upgrade baseline.

## Findings before implementation

| Priority | Area | Evidence and impact |
| --- | --- | --- |
| P0 | Profile survival | `recent_projects.rs` resolved an environment override, HOME or a temporary directory. A Start menu launch and a shell launch could see different preferences, model profiles and recent work. Missing preferences reinstate defaults. Recovery, scheduled backups and receipts use other roots and need continuity. |
| P0 | Existing work | `project_lifecycle.rs` prepared directories and replayed journals before validating the original UUID. Creation checked existence before a separate non-exclusive directory operation, then wrote the manifest before the initial manuscript. Concurrent creation and interrupted initialization need explicit protection. |
| P0 | Deliverable | `tauri.conf.json` requested Debian packages on every host. No Windows installer configuration or artifact inspection checked freshness, target, product or version. A stale binary in target could pass a file-exists check. |
| P1 | Identity | Native window, installer metadata and the WebView showed a crate name, Tauri starter title, generic icons and placeholder publisher fields. Home and Settings used a separate version literal. Keep the existing bundle identifier, Cargo name and keyring service stable. |
| P1 | Packaged permissions | The production webview lacked a CSP. The main capability exposed broad defaults and an unused external opener. Shell registration included diagnostic and test operations outside author workflows. Reduce permissions and keep native dialogs, progress, editing, local workers and IPC working. |
| P1 | Startup and support | Unreadable recent-history data could look like an empty library. Home advertised missing Help, while the editor shipped a guide. About provided transient text. The render boundary logged its raw exception. Support needs a reviewable, content-free summary. |
| P1 | Verification | No tracked workflow checked a clean Linux and Windows build. Browser tests ran the Vite UI with a simulated bridge and a Linux-only browser fallback. Source checks did not verify installed metadata, worker assets, package checksums or launch outside the checkout. |
| P1 | Distribution | The instructions omitted installation, recovery locations, update, downgrade and removal behavior, Secret Service setup, signing status and distinctions between source, native and installed checks. The production output included template SVGs alongside the bundled font notice. |

## Release boundaries

Retain the 0.1.0 preview channel and project format 1.0.0. Build for the current host only. Verify fresh outputs with hashes and metadata without treating hashes as publisher signatures. Keep credentials, models, user data, diagnostics and working directories outside packages. Do not copy arbitrary temporary state into a trusted profile. Test on synthetic folders. No automatic update service, network diagnostics, signing key, public upload or installation over an existing account is part of this pass.

A public release still needs signing and publisher verification, clean virtual machine install, restart, in-place upgrade and removal rehearsals, and supported-platform evidence. A successful build alone cannot establish these outcomes. Multi-process coordination across independent installations and automatic recovery of ambiguous legacy stores are separate work.

## Verification after implementation

- A separate source tree with a fresh locked npm install passed lint, TypeScript, the production frontend build and the web asset checks. The Windows x64 build produced a per-user NSIS package and verified the recorded executable and package sizes, versions and SHA-256 digests.
- Inspection of the NSIS archive showed the application executable and six setup support files. Tauri marks the packaged copy with `__TAURI_BUNDLE_TYPE_VAR_NSS` and restores the standalone file's `UNK` marker. The extracted program matched every byte after that one expected substitution. Offline tests reject missing or duplicate markers and unexpected changes.
- Launched the extracted program outside the checkout in an isolated WebView2 profile at 800 × 600. It retained the earlier manual-save preference and reopened a synthetic chapter. Confirmed a fresh save, denied accidental close with unsaved text, cancelled the quit prompt, then reloaded the renderer. Restoring a private draft did not modify the saved file until the explicit save. The local craft worker completed. Both native picker dialogs opened and cancelled. About and the support summary showed the expected versions without project content.
- Malformed recent-history JSON stayed untouched. Home offered a retry and recovered after the synthetic file was repaired. In two separate launches with HOME absent and a temporary legacy sentinel, on-disk inspection confirmed new manual-save and Local-only defaults in a per-user directory. The sentinel remained in the temporary file. The WebView inspection connection was unavailable on those simulated account launches, so they only substantiate the storage result.
- This was an unsigned application and payload rehearsal. The setup wizard, lifecycle of installed shortcuts, a previous-version upgrade, signing, hosted workflow, Linux build and installation were not exercised locally. Browser checks use a controlled bridge. The large JavaScript chunk warning remains.
