# Stress Harness Operator Guide

This guide is for maintainers or external automation agents running StoryWriter's long-form stress harness outside the normal writer UI.

## Purpose

Use the stress harness to create synthetic projects, run model workflows, collect traces, evaluate story quality, compare model/profile behavior, and test resume behavior without polluting normal recent projects.

The harness is not part of the day-to-day authoring UI. It is a diagnostic and compatibility surface.

## Inputs

A run needs:

- A scenario file from `tests/fixtures/stress/` or another compatible JSON scenario.
- An output directory for generated project artifacts, traces, reports, and evaluations.
- A model service address when the workflow calls a model.
- Optional model profile overrides, including decomposition settings.

Generated projects must be marked with `is_test_artifact: true` in `storywriter.project.json`.

## Route Selection

The selected model profile controls whether large tasks use direct or decomposed routes:

- `decomposition_enabled: false`: direct long-form generation/evaluation route.
- `decomposition_enabled: true`: decomposed planning, section generation/evaluation, aggregation, and repair where supported.

Use decomposition for constrained, sparse, or local models that struggle with full-document generation or evaluation. Use direct routes for stronger models when they produce complete, high-quality outputs without repeated repairs.

## Artifact Locations

Stress runs write under the requested output directory:

- `harness/runs/`: step records, generated manuscripts, trace JSONL, and run state.
- `harness/evaluations/`: rubric scores and findings.
- `harness/reports/`: compatibility reports, batch summaries, regression comparisons.
- `harness/fixtures/`: generated fixture metadata.

Do not commit generated stress outputs unless a task explicitly asks for a small, deterministic fixture.

## Recommended Commands

Use the release-gate and harness scripts documented in the feature quickstart.

Run deterministic local harness tests:

```sh
npm run test:harness
```

Run stress/performance checks only when touching stress-harness code or when validating a release candidate:

```sh
npm run test:perf
```

## Failure Handling

- A malformed model response should be recorded in the trace and recovered or failed closed.
- A partial run should keep completed artifacts and expose a resume point.
- A run that depends on a live endpoint belongs in optional extended testing, not the default release gate.
- If quality changes are being compared across harness revisions, store the comparison in the feature evidence notes rather than in the project root.
