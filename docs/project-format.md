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

## Scene plans and structural history

Optional `scene_structure` data in the existing chapter JSON contains schema 1, a source digest and records. Records include an opaque ID, current zero-based scene index or null, a digest and short quotation anchors, and an author plan. The index is local to a particular text version. A moved scene keeps its ID. An unresolved record keeps its last evidence for review. No migration takes place on open. Older editors can leave stored counts or anchors stale, so check the outline on return. Keep separate JSON files out of manuscript directories.

Narrative order follows the chapter order and raw prose. Ties in restored chapter ordering are resolved deterministically on read. Explicit reorder records the preferred sequence. Story dates can reference an event ID with a signed offset as `event:<id>:<years>`. Older `relative:<label>:<years>` values resolve only when a single exact event matches. Scene references use world and event IDs. No planning data depends on a SQLite cache.

A reviewed change writes affected chapter pairs and a digest-verified `revisions/patches/<digest>.scene.json` group in one save journal. The group holds private before-images and expected resulting disk versions, including metadata. Each before-image retains its exact original metadata (`raw`). If the prose changed, `body` retains the original Markdown. With unchanged prose, `body_version` records a digest of that prose instead. A reversal requires the exact expected current chapter pair and checks this extra digest before reusing the unchanged body. Earlier groups containing full bodies remain readable. Older releases cannot reverse compact groups. Use a current release to review these changes. Reversal checks the whole group and records its inverse. Keep these files with project backups. Ordinary text revisions remain separate. The digest detects changed bytes and does not encrypt or authenticate author data. Deletion and merging can leave recoverable information in history. Local backup, recovery and history copies deserve the same care as the manuscript.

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

## Saving and recovery

The project format remains `1.0.0`. Keep both members of each chapter pair and the complete set of world files. Creation chooses an unused identity if a source file already exists. Ordinary editor saves compare the reviewed bytes with the current source files. The lock in `revisions/.editor-save.lock` coordinates application writers. A pending `revisions/.pending-editor-save` contains private before and after text. Opening can finish publication when the affected files still match one of those states. Preserve a divergent journal for comparison. A rescue copy keeps it under `.rescue/` outside the automatic replay path.

The per-user `.storywriter/editor-recovery/` directory contains readable private draft records keyed by project UUID, qualified tab and editing session. On Windows this is normally under `LOCALAPPDATA`. A record includes title, text, source version, provenance and origin. Moved, cloned and restored projects may have the same UUID, so check the displayed origin before recovery. Legacy records use the old path and have no verified project identity. Keep this directory private. Export and project backup do not include it.

Workspace state stores tab identities and selection. If damaged, its original bytes are preserved before replacement. The application preferences in the per-user settings file are separate from the project's `settings.json`.

The `trash/retired.json` ledger and `trash/<operation-id>/` directories preserve identities and saved deletion payloads. Each archive contains `item.json` and numbered binary files. Keep them together even after restoration. Interrupted changes use `trash/pending.json`. World identity reservations are also recorded in `world/retired-entry-ids.json`.

Ordinary automatic saves group historical snapshots by target over one-minute intervals. Manual changes, accepted suggestions and restores have separate attribution. New snapshots include integrity information. Older records can lack it. History repair preserves the original index in `revisions/repair/`. History and deleted work may contain sensitive writing and can grow over time.

## Independent local backups

Choose **File → Back up or restore…** in a project. Save all documents first to include your latest edits. Choose a parent folder outside the project and give the backup a new name. Backups are manual. Each successful backup creates a separate folder and leaves older copies in place.

Keep these three items together in the backup folder.

- `project/` contains the original project manifest and UUID, manuscripts and links, stories and outlines, world entries and facts, categories, retired IDs, calendar, timeline, review decisions, revisions and verified deleted work.
- `storywriter.backup.json` records the backup version, project ID and each included file’s relative path, byte length and SHA-256 digest.
- `storywriter.backup.sha256` checks the inventory itself for accidental changes. Anyone with access to the backup can read or modify it. Keep it in a trusted location.

The copy leaves out unsaved edits, private draft checkpoints, open tabs, settings, model credentials, caches, conversations, diagnostic captures, harness runs and exports. Authored files and recovered history are copied byte for byte, including any private text you put in them.

To restore without the original project, choose **File → Restore project backup…** on Home. Select the folder containing the inventory, then choose a destination outside the backup and a new folder name. StoryWriter checks the inventory and the copied files before publishing the new project. It refuses altered files, linked paths inside the copy and occupied destinations. If verification fails, keep the backup intact and try a different copy. After success, use **Open project** to open the new folder.

## Harness Artifacts

Stress-test artifacts belong under `harness/` and generated projects must be marked as test artifacts. They should not be added to normal recent projects unless explicitly opened by the user.

## Cache

`cache/story-memory.sqlite` stores derived search fields and passage boundaries for saved sources. It may contain searchable text, so treat the cache as private. Open buffers are overlaid in memory. Removing the cache while the project is closed preserves author files, revisions and decisions. A later search rebuilds it. A locked or corrupt index can fall back to a direct scan. Exported writing does not include this database. A full project backup should preserve the source files and history together.
