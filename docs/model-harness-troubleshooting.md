# Model Harness Troubleshooting

Use this guide when Assistant, continuity, or stress-harness workflows fail.

## Connection Failures

Check:

- Endpoint URL is reachable from the desktop app.
- The model id exists on the endpoint.
- API key is present when required.
- The endpoint supports OpenAI-compatible chat completions.

If remote requests time out, prefer streaming-capable endpoints and keep large tasks on routes that stream or decompose.

## Schema Or Parse Failures

Model control responses must use the documented structured envelope. Common recoverable failures include:

- Fenced JSON.
- Extra prose before or after JSON.
- Top-level findings arrays.
- Tool-call shaped payloads from OpenAI-compatible endpoints.
- Missing workflow labels that can be recovered from context.

If recovery fails, the workflow must fail closed with no project mutation.

## Broad Rewrite Failures

Broad drafting edits should return one complete revised Markdown document, not a giant JSON string.

The harness rejects unsafe outputs such as:

- Empty replacement.
- Replacement identical to the active document.
- Scaffolding text instead of manuscript text.
- Truncated or heavily condensed polish outputs.
- Near-no-op long-document polish outputs.
- Diff actions whose `original_text` does not match the loaded editor snapshot.

If a model keeps producing invalid broad edits, enable large-task decomposition on that profile or choose a stronger model.

## Context Problems

The harness should use the open editor version for active, pinned, or requested documents when the document is open. If unopened, it reads from disk.

If the model says context is missing:

1. Check that the project catalog includes the target document.
2. Check whether the model requested the correct document id.
3. Check context traces for loaded vs excluded documents.
4. Confirm the source document is not blank in the open editor.

## Live Endpoint Testing

Live endpoint tests are optional extended checks. They must not be required by the lean release gate because they depend on local network, model availability, cost, and generation latency.

Store story-only live outputs outside tracked project files for manual inspection when useful, but do not commit those outputs.
