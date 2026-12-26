# Model Harness Troubleshooting

If a request fails, keep the current draft open and check the operation's
status before trying again. Model checks and inference are optional. File
operations work independently of the endpoint.

## Connection Failures

| Symptom | What to check |
| --- | --- |
| Connection failed or timed out | Verify the service is running at the displayed base and supports `/v1/models` and `/v1/chat/completions`. Use the destination itself. Redirects are disabled. |
| Profile missing or changed | Reopen the [profile editor](model-profiles.md), check the selected model and refresh the preview. A changed destination needs fresh authorization. |
| API key unavailable | Unlock Windows Credential Manager, macOS Keychain or the Linux Secret Service session. On Linux also check the session D-Bus service. Re-enter a session-only key if needed. |
| API key migration incomplete | Unlock the device store and retry with the original settings intact. A temporary key works only for the same destination. Keep the unresolved legacy file private. |
| `runtime_mismatch` in a reference trial | Stop before sending content. Compare the confirmed URL, profile alias, server build, local weight digest, slots and per-slot window with your [reference manifest](stress-harness.md#confirm-a-reference-run). Hash only the independently selected local file. Repeat verification after restart. |

## Schema Or Parse Failures

A successful connection does not guarantee a usable reply. An endpoint may
reject the requested JSON option or streaming. Each fallback or repair uses
the same operation budget. Repeated failures stop the operation.

- **Truncated** means the provider hit a length limit. Reduce the request or
  allow section processing and review a fresh proposal.
- **Interrupted** or **unknown completion** means the expected terminal
  evidence was missing. Partial text cannot authorize a change.
- **Refused** means the service declined the request. Review the instruction
  before submitting another request.
- **Stop** revokes further local work. The remote server may still finish
  processing a request already sent. Check its activity before restarting it.

A response over 8 MiB is rejected. Direct operations have a ten-minute
deadline and at most 12 sends. Planned section work has a 30-minute deadline
and a maximum of 12 plus four sends per target, capped at 128. A workflow
may stop earlier.

## Broad Rewrite Failures

Review the exact destination and the selected text before applying an edit.
A stale or ambiguous match, empty replacement, unchanged output or overlapping
edits can invalidate a proposal. If unchanged text moved to a unique location,
review the new diff before accepting. Missing section results prevent a
complete rewrite. For a continuity audit, check which sections are missing
and which findings have verified source locations.

A **not run** audit may mean the current draft was blank or no model was
available. An incomplete audit has gaps in its coverage. Neither state means
the manuscript was checked and found consistent.

For section audits, a **Repair Section** step means the harness requested a
second review of the same target within the approved scope. It makes at most
one such correction per section. A transport interruption stops subsequent
sections. If gaps remain, check the listed sections and confirm that relevant
worldbuilding records are pinned and included in the request preview.

## Context Problems

Review the included and omitted sources in the preview. A blank editor tab
takes precedence over the saved version. Restricted scopes omit prior chat
history, and follow-up retrieval cannot expand the approved source list.
A changed input, expired preview or reused approval requires another review.

The context limit covers the rendered instructions, history, catalog,
manuscript, evidence, reply and safety margin. When no verified tokenizer is
available, the local estimate is conservative. A shortfall may remain even
after optional material is removed. Narrow the scope, resolve oversized pins
or allow sections on a suitable profile. Avoid increasing a limit solely
because a model claimed a larger window.

## Local diagnostics

Open **Local diagnostics** in the approval dialog to check the destination
and expiry. Default recovery records in `ai/traces/recovery-v2.jsonl` contain
operational fields such as workflow, status flags and counts. Keep generated
traces out of source control.

**Enable raw capture for 5 minutes** allows only a small control envelope with
workflow and status for this project. Arbitrary prose, prompts, titles and
credentials remain excluded. The separate capture file is stored under the
application data directory. Unsafe payloads are skipped. Expiry is enforced
on access, and raw session captures are cleared at startup.

Choose **Purge captures** to remove captures and recovery traces immediately.
If cleanup fails, check file permissions and locks, then retry. A failure may
leave files on disk. Never attach private source files, raw model output,
full paths or credentials to a bug report.

## Live Endpoint Testing

Use the [offline harness](stress-harness.md) for required checks. Synthetic
mode generates test data. Replay consumes ordered artificial replies. Neither
contacts a model. A local llama.cpp request performing inference counts as
live and requires explicit approval. Ask for the endpoint URL before an
agent-run test and use only disposable text and an isolated output directory.

Follow the [live trial instructions](stress-harness.md#confirm-a-reference-run)
for a reference run. Missing usage or device placement is unavailable.
A successful smoke check alone cannot demonstrate reliable long-form behavior.
Keep manual responses, reports and trace files outside version control.

## Manual desktop credential check

On a test desktop with an unlocked operating-system credential store, run the
following in a fresh PowerShell session at the repository root. The ignored
test uses a temporary app-data root and a random credential, checks the saved
metadata and an independent native read-back, then verifies deletion. It does
not contact a model or read your saved profiles.

```powershell
$env:STORYWRITER_MANUAL_VAULT = 'disposable'
cargo test --locked -j 1 --manifest-path src-tauri/Cargo.toml --test model_connection_profiles_tests manual_native_credential_round_trip -- --ignored --exact
```

Confirm that one test ran. On Linux or macOS with a POSIX shell, prefix the
same Cargo command with `STORYWRITER_MANUAL_VAULT=disposable`. A session-only
fallback is insufficient to pass this native check. The offline profile suite
uses an isolated vault double for locked storage and migration failures.
