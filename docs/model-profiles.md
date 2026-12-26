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
checksum. On Windows, set `$weights` to the absolute path of the GGUF file. Run this
from the server directory if you have chosen the loopback address below.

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

## Scope and approval

1. Start a chat, edit or audit. Inspect the local preview before sending.
2. Confirm the displayed destination and choose **Current document only**,
   **Current and selected documents**, or **Entire project**. Review the included
   and omitted sources. Restricted scopes exclude prior chat turns. A required
   pin outside the selected scope must be included or unpinned.
3. Check the budget and processing route, then choose **Approve and send**.
   A preview is single-use and expires after five minutes. Use **Refresh
   preview** after expiry and review the current inputs again.

Follow-up retrieval stays within the approved scope. An intentionally blank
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
