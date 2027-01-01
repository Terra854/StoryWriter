# Model Profile Setup Guide

A model profile is an application setting shared across projects. You can open,
write, save and export without a profile or running model. Enable AI only when
you want to send material to a service you control or trust.

## Required Fields

| Field | What to enter |
| --- | --- |
| Name | A recognizable label, such as the model and machine it runs on. |
| Model service address | An OpenAI-compatible HTTP or HTTPS base. For a local llama.cpp server this might be `http://127.0.0.1:8080/v1`. Leave credentials, query strings and fragments out of the URL. |
| Model name | The exact identifier listed by the server, including any alias. |
| Request mode | `chat` for chat completions. |
| Context limit | The window available to a single request, including instructions, input and generated output. Use at least 1,024 tokens. Verify the actual allocation before using the default of 32,768. |

For a local Gemma 4 profile, see [Running llama.cpp locally](#running-llamacpp-locally).
Other endpoints require their own confirmed address and model. StoryWriter
does not automatically switch destinations after a failure.

## Running llama.cpp locally

The reference setup uses [llama.cpp b13721](https://github.com/ggml-org/llama.cpp/releases/tag/b13721)
and [Gemma 4 12B QAT Q4_0](https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/tree/29d097773436b69ff9feafd636ab4cf873786537).
Download the server for your hardware and verify the model file against its publisher's
checksum. On Windows, set `$weights` to the absolute path of the GGUF file and
`$server` to the absolute path of your trusted `llama-server.exe`.

### Start and stop from the repository

With Node.js installed, run these commands from the repository root. The first
checks local paths, the GGUF header and launch options without running the server or contacting
any endpoint. The second starts one local server when you explicitly request it.

```powershell
node scripts/local-model.mjs check --server "$server" --weights "$weights"
node scripts/local-model.mjs start --server "$server" --weights "$weights"
```

Wait for **Ready** and keep the terminal open. Press **Ctrl+C** in that terminal
to stop the server it launched. The launcher refuses an occupied port and leaves
existing servers alone. It checks the model path, alias, slot count and context
through loopback metadata only. It sends no prompts or API keys, downloads no
weights and leaves StoryWriter settings unchanged. If loading fails or takes
longer than three minutes, the launcher stops its child. Use the manual command
below to inspect startup diagnostics.

For a different local profile, supply matching `--port`, `--alias` and `--context`
options to both commands. The host stays fixed at `127.0.0.1`. The default flags
are for the reference Gemma setup. For an additional identity check, append
`--manifest "$manifest"` with the [trusted operator manifest](stress-harness.md#confirm-a-reference-run).
This checks the selected file's SHA-256 and configuration before launch and
compares the server build when it becomes ready. Without this file the launcher
does not verify the model checksum. Keep the manifest and weights outside the repository.

### Start manually

From the server directory, use the following command for the reference setup.

```powershell
.\llama-server.exe -m $weights --host 127.0.0.1 --port 8080 --alias storywriter-gemma4-12b `
  --ctx-size 32768 --parallel 1 --gpu-layers all --flash-attn on --offline `
  --reasoning off --no-context-shift --no-mmproj --no-ui --no-slots --metrics `
  --cors-origins localhost --cache-ram 0 --no-cache-idle-slots
```

Use `http://127.0.0.1:8080/v1` as the service address, `storywriter-gemma4-12b`
as the model name, and chat mode with a 32,768-token window. Leave the API key
empty for this local server. Test a short disposable draft before sending project
material. For reproducible runs, follow the [operator guide](stress-harness.md#confirm-a-reference-run).

## API keys

Leave **No API key** selected for a keyless server. For a protected service,
choose **Enter a new API key**. StoryWriter verifies a write to the operating
system's credential store before saving its reference. Only key availability
and storage status appear in profile summaries. The editor never fills the key
field from a saved API key.

- **Keep saved API key** retains the current authorization. Changing the destination
  or model requires a replacement or **Remove saved API key**.
- **Use for this session only** holds the replacement in memory. Enter it again
  after restarting. If protected storage is unavailable, check the profile card
  for a session-only or unavailable status.
- If an older profile contains a plaintext key, StoryWriter attempts to migrate
  it. A failed read-back leaves the original file untouched. Unlock the device
  store and refresh profiles. A temporary replacement for the same destination
  can be used while migration is pending. Avoid copying that legacy file into
  projects, diagnostics or support requests.

## Recommended Defaults

Start with a moderate drafting temperature and a lower editing temperature.
Use deterministic settings for audits and checks. The operation preview shows
the effective model, settings and any workflow-specific overrides. Turn off
**JSON response format** if the endpoint rejects the format option. Structured
workflows still validate the returned data.

## Capability Checks

Choose **Test** on the saved profile. This contacts the configured service to
list models and submit a short structured probe. Open **Capability evidence**
to see the trial counts, warnings, and any context claim.

A readable JSON reply can still declare that structured output is unsupported.
A recovered reply required extra parsing. One successful trial demonstrates
that particular request only. Model-reported capacity cannot change the saved
context limit or establish long-form reliability. Changing the destination or
model invalidates the previous evidence. Test the new configuration separately.

### Readiness for the chosen model

Check the profile shown in the Assistant or Continuity panel for the current
chapter. Switching profiles changes the destination used by the next preview.
An untested connection allows reviewed chat. Test the profile before asking
for structured editing or an audit. A warning leaves the profile available
for review. A failed connection or unavailable API key blocks requests.
A missing selection needs a new choice in the Assistant.

A connection failure replaces earlier passing evidence only if the saved
profile still matches the one tested. A check blocked by local privacy
settings does not count as a failed connection. Selecting **Check model
profile** opens the relevant controls. It never starts a test on its own.

## Scope and approval

1. Start a chat, edit or audit. Inspect the local preview before sending.
2. Confirm the displayed destination and choose **Current document only**,
   **Current and selected documents**, or **Entire project**. Review the included
   and omitted sources. Restricted scopes exclude prior chat turns. A required
   pin outside the selected scope must be included or unpinned.
3. Check the budget and processing route, then choose **Approve and send**.
   A preview is single-use and expires after five minutes. Use **Refresh
   preview** after expiry and review the current inputs again.

For chat, continuation, selection edits and continuity, the preview counts the
first rendered request for the selected processing route. It includes system
instructions, included evidence, message framing and the allowance for a reply.
The input estimate uses a conservative one-token-per-UTF-8-byte bound plus framing.
Changing between a direct audit and an audit by section can change this estimate.
The section count covers planned targets. Follow-ups and repairs add calls, so a
first-request estimate cannot predict the total usage or elapsed time.
A short visible question may therefore exceed a small window. A blocked
preview does not contact the provider. Verify the server window before
increasing the profile limit. Additional evidence, repairs and later passes
must still fit when dispatched.

Use **Allow full-document follow-ups** only after reviewing the catalog.
Enabling it permits the assistant to request the listed documents in full
during this request. A narrower scope may omit this option. An intentionally blank
open draft takes precedence over its saved version. Inspect the proposed diff
before accepting. Rejection leaves your manuscript unchanged.

## Large-Task Decomposition

**Direct** keeps a fitting request together. Enable **Decompose large tasks**
in the profile to allow **Automatic** processing for broad edits and audits.
The harness reserves space for a reply and a safety margin on each request,
including retries. Required material that cannot fit blocks the request.
Narrow the scope or choose a larger verified window.

Section audits show completed and missing targets. Source locations identify
where verified evidence came from. A partial audit cannot establish that the
rest of a chapter is consistent. Review missing sections separately.

## Troubleshooting

See [Model harness troubleshooting](model-harness-troubleshooting.md) for
connection errors, incomplete responses and local diagnostic controls.
