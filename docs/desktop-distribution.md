# Installing and checking StoryWriter previews

StoryWriter is an experimental desktop application. Back up the project and save pending drafts before changing versions. Projects still use format 1.0.0. No account, API key, local model or network connection is needed for ordinary writing after the system prerequisites are installed.

## Which file to use

| Host | Local build output | Requirements |
| --- | --- | --- |
| Windows x64 | `src-tauri/target/release/bundle/nsis/StoryWriter_0.1.0_x64-setup.exe` | Per-user installation. If WebView2 is missing, setup downloads Microsoft's bootstrapper. Have the runtime installed before testing offline. |
| Debian-family Linux x64 | `src-tauri/target/release/bundle/deb/storytelling-ai-canvas_0.1.0_amd64.deb` | Build and test on a matching distribution. Install the declared packages and use a graphical session. A session bus and unlocked Secret Service are needed to retain API keys. |

These are the expected outputs for 0.1.0. Build each package on its own platform. macOS distribution and automatic updates are outside this preview. The [audit](release-readiness-audit.md) separates observed checks from pending ones.

## Verify before installing

The local preview build skips signing. Use a trusted build you made yourself or verify a publisher's signature and checksum through a separately trusted channel before installing distributed software. Stop if the source is unknown or the digest differs. A hash beside a download only detects changes when the comparison value is trusted. Do not disable operating system protections.

For an existing local build, run `npm run desktop:verify` in the checkout. This checks native metadata and recomputes the executable and installer hashes against `release-manifest.json` beside the package. To check just a downloaded file, use `Get-FileHash -Algorithm SHA256 -LiteralPath .\StoryWriter_0.1.0_x64-setup.exe` on Windows or `sha256sum storytelling-ai-canvas_0.1.0_amd64.deb` on Linux. Compare the entire digest.

During bundling Tauri writes a three-byte NSIS marker into the packaged program. The standalone binary in the manifest therefore has a different digest. To compare an installed or extracted copy with this verified local build on Windows, run `node scripts/desktop-release.mjs installed "C:\path\to\storytelling-ai-canvas.exe"`. The check permits just that one substitution and rejects any other difference.

1. Quit all StoryWriter windows. Keep an independent copy of your projects outside the application and installer directories.
2. On Windows, run the verified setup as your normal user. On Linux, open a terminal in the package directory and run `sudo apt install ./storytelling-ai-canvas_0.1.0_amd64.deb`. Check the proposed package changes before proceeding.
3. Start **StoryWriter** from the desktop menu as your normal user. The executable still uses the name `storytelling-ai-canvas`. Check **Help → About StoryWriter** for the version, preview channel and project format.
4. Try a disposable chapter first. Save, quit, reopen and check the text. Use **Open project** on the original folder if the recent list is missing. **Retry recent projects** refreshes an unavailable list.
5. To update, repeat these steps with the verified newer installer. Windows setup disallows downgrades. If an update fails, preserve both the original folder and backup. Test any previous application version on a separate copy first.

To remove the application, use **Installed apps** on Windows or `sudo apt remove storytelling-ai-canvas` on Linux. Keep any data-removal option off when preserving settings. Uninstalling the application is not a secure erase operation. Treat projects, backups, local state, browser preferences, credentials and separately installed model files as independent. Remove saved API keys through Settings before uninstalling if you intend to retire them. Check the provider separately if a key also needs revocation.

## Local data and startup warnings

- Your chosen project folder contains the manuscript, notes and history. Keep independent copies in a different location. Application preferences and OS credentials are outside project backups.
- The profile directory is `.storywriter` under a per-user location. StoryWriter checks `LOCALAPPDATA`, `HOME` and `USERPROFILE` in that order. A single recognized existing profile takes precedence over a fresh location. Multiple distinct profiles cause an error. Preserve each directory and select a trusted one explicitly. Avoid merging files by hand.
- The old temporary `storywriter` fallback is never imported automatically. If only temporary settings evidence exists, check the new manual-save and Local-only defaults. Review Settings before reconnecting a model or enabling automatic saves. Keep earlier copies for recovery.
- Draft recovery uses the historical `.storywriter/editor-recovery` location. Scheduled backup state, interrupted export records and Save All receipts use Tauri's per-user local application directory under `com.terra854.storytelling-ai-canvas`. The OS keyring service remains `StoryWriter.ModelProfiles`.
- For isolated operation, set `STORYWRITER_APP_DATA_DIR` to a trusted absolute directory before launch. It redirects the native profile, receipts and schedule state there, with drafts under its `.storywriter/editor-recovery` child. A blank value is ignored. A relative path is rejected. This setting does not isolate browser storage or the operating system keyring. Use a disposable OS profile for installer tests.
- If close protection fails to register, save manually and use **Retry close protection**. Avoid the system close button until the warning clears. If preferences fail to load, check access permissions and competing profiles, then retry. Keep any damaged file for recovery.
- **Help → Report an issue** shows the exact summary available for optional copying. Review what you paste. Omit private paths, project text, model details, account information and diagnostic traces. Nothing is automatically submitted.

## Build and validation procedure

Use the [repository prerequisites](../README.md#requirements). The manual **Validate desktop packages** workflow selects Windows Server 2022 or Ubuntu 24.04 runners, Node 22.14 and Rust 1.99. It has read-only repository access. It builds and checks packages on both hosts and exercises installation and removal in those disposable environments. It never publishes a release. Review each runner's results before relying on it.

```sh
npm ci
cargo fetch --locked --manifest-path src-tauri/Cargo.toml
npx playwright install chromium
npm run test:full
npm run desktop:package
npm run desktop:verify
```

Provision browser dependencies on Linux as needed. Package tools such as NSIS may require a first-run download. The test harness uses synthetic projects and has no live inference requirement. Browser smoke tests exercise a simulated desktop bridge, so also run a native rehearsal.

The packaging command checks the source versions, bundle configuration and web assets, uses the locked local CLI and Cargo lockfile, and validates the expected host output. It records file names, sizes, SHA-256 hashes, version, platform and architecture. Keep the manifest with its build, outside version control. An installer build that fails can leave an earlier package in place. Only use a fresh successful build.

### Before public distribution

- Build from a clean trusted revision. Record the commit, toolchain, host and architecture. Inspect the installed executable, launcher, package metadata, icons, application license and third-party notices. Include only intended runtime files. Check for unexpected documents, maps, symbols, weights, traces or credentials.
- Use disposable graphical machines with no checkout or developer tools. Verify fresh installation, first start offline, file picker, save/reopen, interrupted draft recovery, revision history, backup, export and cancellation with a synthetic project. Confirm keyboard access at 800 × 600 and ordinary desktop sizes. Test locked or missing keyring access without saving a real key.
- Repeat from the previous supported version. Record hashes of unchanged documents. Check one launcher, retained settings and backup schedule, no duplicate profiles, and expected handling of an older installer. Remove, reinstall and compare project contents and recovery state. Record any untested upgrade path explicitly.
- Validate publisher signing, timestamp, distribution checksums, dependency notices and the supported OS matrix before uploading anything. Recompute hashes after signing. Store signing credentials outside the repository.

## Rehearse a writing session before release

Use a disposable profile and synthetic projects outside the checkout. Keep the automatic suite offline. For optional live checks, use a model endpoint approved by its operator and review the destination and scope before each request. Keep traces, generated text and backups outside the repository.

1. Start the application with a fresh WebView profile. Record the launch conditions, time to Home and time from opening a project to the first visible typed character. Repeat with a warm profile. Keep process launch, WebView paint and project loading as separate measurements.
2. Create two chapters and an unsent question. Switch chapters, hide the Assistant and return. Check that only the originating chapter restores the question. Attach a different passage. Verify that the author must choose or edit the question before proceeding. Cancel the preview and check the text again. Cancel a project close, then explicitly discard the drafts and reopen. The private question should be gone.
3. Choose an untested profile next to a tested one. Confirm that Continuity identifies the untested destination. Open its Settings control and check that focus reaches the correct Test button without starting a test. Explicitly select a usable profile before continuing.
4. For a live control, put the sole key in a sealed container in one scene, then use that same key from a pocket before the container can open. Check the two source links, the highlighted quotations and the review task's initial Normal priority. Keep the key in the pocket in the corrected version. Open a different object while the container remains sealed. Compare both direct and automatic audits. A compatible or ambiguous pair should never propose a corrective edit or demand a High priority. A neutral question may remain. Confirm the manuscript has not changed after any model request.
5. Review a two-chapter publication, change and save a selected chapter, then try publishing the old proof. Check that the destination remains absent. Prepare a new proof, inspect the text and verify that private task and planning notes are absent. Open **File → Revision history…** and confirm that the earlier text can be previewed.
6. Create a world entry and a private plan, then back up and restore the project into a different directory. Compare every chapter body and inspect the restored plan, world entry and task. Alter one file in a **disposable second copy** of the backup. Verify that restore refuses the altered copy without creating the requested project. Preserve the original project and verified backup.
