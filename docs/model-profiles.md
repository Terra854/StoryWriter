# Model Profile Setup Guide

Model profiles are app-level settings. They are not stored inside StoryWriter project folders.

## Required Fields

Each profile needs:

- **Name**: user-facing label.
- **Model service address**: OpenAI-compatible endpoint base URL.
- **Model name**: model id sent to the endpoint.
- **Request mode**: currently `chat`.
- **Context limit**: practical context window for prompt construction.

Optional fields:

- API key, when the endpoint requires one.
- Per-mode temperature defaults.
- JSON response-format support.
- Large-task decomposition.

## Recommended Defaults

Use conservative defaults by workflow:

- **Drafting**: moderate temperature for prose generation.
- **Editing**: lower temperature for precise edits.
- **Analysis**: deterministic or near-deterministic settings for audits and validation.

The exact defaults should be tuned per endpoint. Avoid story-specific prompt or profile settings.

## Large-Task Decomposition

Enable decomposition when a model:

- Fails to transform a whole manuscript consistently.
- Truncates long outputs.
- Produces incomplete continuity findings.
- Performs better when asked to plan, rewrite/evaluate sections, then assemble.

Leave decomposition disabled when a stronger model can reliably handle the whole document directly. The direct route remains the preferred path when it works because it avoids extra latency and phase coordination.

## Capability Checks

Run capability checks after creating or editing a profile. A capability check records:

- Connectivity.
- Structured output behavior.
- Context limit notes.
- Warnings about malformed output or long-form suitability.

Capability notes are guidance, not a hard block. The Assistant model selector chooses which profile to use for the current request.

## Troubleshooting

If a profile appears connected but AI work fails:

1. Confirm the endpoint exposes `/v1/models` or compatible chat completion routes.
2. Confirm the selected model id matches the endpoint.
3. Disable JSON response format if the endpoint rejects `response_format`.
4. Enable decomposition for broad rewrites or large audits on weaker models.
5. Check `docs/model-harness-troubleshooting.md` for response parsing and transport issues.
