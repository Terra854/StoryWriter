# Stress harness operator guide

Use this local diagnostic tool with synthetic scenarios and a separate output directory. Keep that directory private and outside the repository. The operator writes generated projects marked `is_test_artifact`, reports, evaluation records and recovery data. Generated manuscripts and reviewer packets can contain model output even when the default diagnostic trace contains only metadata.

## Choose a mode

| Mode | Inputs and meaning |
| --- | --- |
| `synthetic` | Generate a deterministic project offline. This is also the default for legacy requests. Model rates are unavailable. |
| `replay` | Consume an ordered artificial JSONL fixture. Phase, section, attempt and request fingerprint must all match. Replay rates are separate from live rates. |
| `live` | Require an explicitly selected saved profile, fresh endpoint confirmation, trusted manifest and local model file. Verify identity before sending. Fail closed on mismatch. |

A configured address alone grants no permission to send. Use `npm run test:harness` for the offline suite with a nonempty-target guard and `npm run test:perf` for performance observations. The release gate runs lint, unit tests, the frontend build, backend tests and the harness. Keep model trials separate.

## Run and recover a replay

From the repository root in PowerShell, build the manual operator and select a fresh destination.

```powershell
cargo build --locked --manifest-path src-tauri/Cargo.toml --example harness_operator
$op = 'src-tauri/target/debug/examples/harness_operator.exe'
$out = (New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))).FullName
$scenario = 'tests/fixtures/stress/long-form-generation-harness.scenario.json'
$fixture = 'tests/fixtures/stress/replay/three-sections.jsonl'
& $op run --mode synthetic --scenario $scenario --output $out
$paused = & $op run --mode replay --scenario $scenario --fixture $fixture --output $out --interrupt-fixture tests/fixtures/stress/replay/interrupt-after-first.json | ConvertFrom-Json
if ($LASTEXITCODE -ne 3 -or $paused.reason -ne 'replay_interrupted') { throw 'Unexpected replay result' }
& $op inspect --report $paused.report_path
& $op resume --report $paused.report_path
```

The replay-only interruption happens after committing the first target. Inspection never advances a cursor. Resume verifies the frozen inputs and completed outputs before scheduling remaining work. A report without a compatible checkpoint is inspectable only. Preserve the entire output tree including `runs/`, `reports/`, `evaluations/` and `fixtures/`. Avoid moving individual files, editing checkpoints or rerunning into an active directory.

Exit 0 means completion or successful inspection. Exit 2 means invalid inputs or incompatible evidence. Exit 3 means failed, cancelled or partial execution. Exit 4 means a send may have happened without a durable receipt. Investigate provider activity before explicitly approving another send with `resume --report PATH --retry-uncertain ATTEMPT_ID`. A retry may generate another response and incur costs. Leave the run paused if unsure.

## Confirm a reference run

Start the [local server](model-profiles.md#running-llamacpp-locally). Choose the profile ID from your own saved profiles and the weights independently from the server. Never put keys on the command line.

Prepare a private JSON manifest outside the repository using the fields in
[`ReferenceManifest`](../src-tauri/src/services/stress_runner/reference_runtime.rs).
Use schema version 1, runtime `llama.cpp`, the trusted release build ID, the
model publisher's repository, full revision and SHA-256, and the selected
filename and quantization. Set the base URL, model alias, total slots and
context per slot to the values you chose at launch. Do not populate the
manifest from an unverified server response.

Set `$manifest` and `$weights` to the absolute paths of the manifest and model
file. Set `$profileId` and confirm the destination in `$confirmedBase` before running.

```powershell
$identity = @('--confirm-endpoint', $confirmedBase, '--runtime-manifest', $manifest, '--model-file', $weights)
& $op run --mode live --scenario $scenario --output $out --profile $profileId @identity
# For a compatible paused live report only, confirm the endpoint again before continuing.
& $op resume --report $liveReport @identity
```

The local SHA-256, repository revision, quantization, alias, build, model path, slots and context must agree with the trusted manifest and the service's models and props responses. A server-supplied path is never used to locate weights. Check the profile window, output reserve and per-slot capacity when a prompt is blocked. Permission to split does not guarantee every section fits. A repair or fallback consumes another attempt. A refusal, interrupted stream or length stop cannot yield an accepted chapter. Compare inference counts with independent service logs. Metadata and counting contacts are separate. Unknown usage or placement stays unavailable.

The reference operator requests a strict JSON schema with a single string property named `text`. Enable structured output on the saved profile. A plain JSON object can still contain a different key, so the runner checks the field and rejects empty prose. A server that rejects the schema cannot supply a successful reference result through a silent format downgrade.

## Compare and review

Choose compatible baseline and candidate report paths. Vary exactly one of `prompt_revision`, `retrieval_policy` or `model`. Keep scenario, mode, evaluation policy and expected evidence fixed. Missing results remain visible. Precision and recall need labeled evidence and a nonzero denominator. Style counts describe text and cannot establish a literary preference.

```powershell
$pair = @('--baseline', $baseline, '--candidate', $candidate, '--variable', 'prompt_revision')
& $op compare @pair
$review = & $op blind-create @pair --output $out | ConvertFrom-Json
# Read a case ID from the masked packet. Use a non-identifying reviewer code.
& $op blind-vote --session $review.session --case $caseId --reviewer $code --choice a
& $op blind-close --session $review.session
```

Give reviewers only `reviewer/packet.json`. Keep `private/session.json` and the source reports with the operator. Record one choice per reviewer and case using `a`, `b`, `tie` or `insufficient`. Closing seals the vote set and reveals assignments and counts. Report sample sizes, missing cases, abstentions, ties and individual regressions alongside gains. Without decisive votes, leave preference unresolved.

See [model profiles](model-profiles.md) for credential and disclosure controls and [troubleshooting](model-harness-troubleshooting.md) for safe diagnostics.
