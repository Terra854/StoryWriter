# Local Project Format Guide

StoryWriter projects are local folders of Markdown, JSON and JSONL files. The format remains `1.0.0`. The additional review and link fields are optional when reading older projects.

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

Optional claims live in `world/entries/<entry-id>.facts.jsonl`. Each record identifies its owning entry, predicate, value, source, authority, confidence and optional validity years. A proposed claim may also have a versioned source quotation. An accepted claim can have a limited validity period. Competing values with overlapping dates for the same predicate require review.

`world/retired-entry-ids.json` records retired identifiers. Preserve this file when moving a project. Recreating a deleted entry by name receives a new identity.

## Source identity and review

A manuscript reference includes the project, story and chapter IDs. Other references specify a world entry, fact field or event. Passage positions count UTF-16 units in the original text with an exclusive end, alongside the exact quote, neighboring text and a SHA-256 field version. Stored entity links can carry an anchor and a resolution status. Older offsets require verification before reuse.

`ai/continuity-issue-states.json` stores review decisions with their source, evidence key and dependencies. Old ambiguous rows remain available for inspection. The application does not assign them to an arbitrary matching chapter.

## Revisions And AI Artifacts

- `revisions/manifest.jsonl`: revision metadata.
- `revisions/patches/` stores snapshots. Preserve each world revision's `.world.json` companion along with its Markdown. The companion contains the original metadata and fact records. A missing or damaged referenced companion stops a complete restore. Historical notes-only snapshots remain usable.
- `ai/`: conversations, context plans, suggestions, and traces.

AI suggestions must remain reviewable. They must not overwrite Markdown files until the user accepts them.

## Harness Artifacts

Stress-test artifacts belong under `harness/` and generated projects must be marked as test artifacts. They should not be added to normal recent projects unless explicitly opened by the user.

## Cache

`cache/story-memory.sqlite` stores derived search fields and passage boundaries for saved sources. It may contain searchable text, so treat the cache as private. Open buffers are overlaid in memory. Removing the cache while the project is closed preserves author files, revisions and decisions. A later search rebuilds it. A locked or corrupt index can fall back to a direct scan. Exported writing does not include this database. A full project backup should preserve the source files and history together.
