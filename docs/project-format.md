# Local Project Format Guide

StoryWriter projects are local folders made of standard files. The canonical project-format contract is maintained with the feature planning artifacts.

## Root Files

A project root contains:

- `storywriter.project.json`: project manifest and format version.
- `settings.json`: project settings.
- `workspace-state.json`: open tabs and workspace state.
- `calendar.json`: calendar labels and chronology settings.

Opening a folder without `storywriter.project.json` should fail with an actionable error.

## Manuscripts

Stories live under `stories/<story-id>/`.

Each manuscript document uses a Markdown/body file plus JSON metadata:

- `stories/<story-id>/manuscript/<document-id>.md`
- `stories/<story-id>/manuscript/<document-id>.json`

The Markdown file is the author-facing prose. The JSON file stores title, kind, status, order, counts, links, and timestamps.

## World Entries

World entries live under `world/entries/`.

Each entry uses:

- `world/entries/<entry-id>.md`: author-facing worldbuilding prose.
- `world/entries/<entry-id>.json`: category, name, status, aliases, summary, and metadata.

The 0.1 UI treats world entries as documents, not metadata forms. Derived facts and time ranges may exist later for indexing and AI retrieval, but authors should not have to maintain them manually.

## Revisions And AI Artifacts

- `revisions/manifest.jsonl`: revision metadata.
- `revisions/patches/`: patch or snapshot payloads.
- `ai/`: conversations, context plans, suggestions, and traces.

AI suggestions must remain reviewable. They must not overwrite Markdown files until the user accepts them.

## Harness Artifacts

Stress-test artifacts belong under `harness/` and generated projects must be marked as test artifacts. They should not be added to normal recent projects unless explicitly opened by the user.

## Cache

`cache/` contains rebuildable indexes or acceleration data. User content must not be canonical only inside `cache/`.
