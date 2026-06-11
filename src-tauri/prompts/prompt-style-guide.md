# Prompt Style Guide

- Keep workflow purpose, input context, output contract, and safety rules separate.
- Ask for structured response envelopes whenever proposed actions are expected.
- Make user review mandatory for manuscript changes and world-fact changes.
- Keep model-specific workarounds in model profile notes, not generic templates.
- Keep templates provider-neutral. Do not name specific model families, hosted providers, local endpoint brands, quantization formats, or one-off story scenarios in reusable prompts.
- Route large-task behavior through profile capabilities such as decomposition and structured-output reliability instead of hardcoding assumptions about small, sparse, dense, or frontier models.
- Keep recovery instructions shape-based: describe invalid JSON, missing fields, truncated Markdown, unsafe diffs, or incomplete findings rather than blaming a model family.
- Keep examples generic and contract-shaped. Story-specific evidence belongs in feature evidence notes or untracked local notes, not in prompt templates.
