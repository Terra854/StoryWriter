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

The Markdown file is the author-facing prose. The JSON file stores title, kind, status, order, counts, links, and timestamps. Link anchors refer to raw UTF-16 coordinates, including every carriage return. Editor decorations map these to display coordinates. Conflicting assignments keep their evidence for manual repair.

## Scene plans and structural history

Optional `scene_structure` data in the existing chapter JSON contains schema 1, a source digest and records. Records include an opaque ID, current zero-based scene index or null, a digest and short quotation anchors, and an author plan. The index is local to a particular text version. It never establishes chronology. A moved scene keeps its ID. An unresolved record keeps its last evidence for review. New records store an optional count of identical passages. Without a verified earlier text, an older record missing that count may need manual reassignment after a rewrite. Recovering a historical plan creates an unassigned record with a fresh identity. No migration takes place on open. Older editors can leave stored counts or anchors stale, so check the outline on return. Keep separate JSON files out of manuscript directories.

Narrative order follows the chapter order and raw prose. Ties in restored chapter ordering are resolved deterministically on read. Explicit reorder records the preferred sequence. Story dates can reference an event ID with a signed offset as `event:<id>:<years>`. Older `relative:<label>:<years>` values resolve only when a single exact event matches. Scene references use world and event IDs. No planning data depends on a SQLite cache.

A reviewed change writes affected chapter pairs and a digest-verified `revisions/patches/<digest>.scene.json` group in one save journal. The group holds private before-images and expected resulting disk versions, including metadata. Each before-image retains its exact original metadata (`raw`). If the prose changed, `body` retains the original Markdown. With unchanged prose, `body_version` records a digest of that prose instead. A reversal requires the exact expected current chapter pair and checks this extra digest before reusing the unchanged body. Earlier groups containing full bodies remain readable. Older releases cannot reverse compact groups. Use a current release to review these changes. Reversal checks the whole group and records its inverse. Keep these files with project backups. Ordinary text revisions remain separate. The digest detects changed bytes and does not encrypt or authenticate author data. Deletion and merging can leave recoverable information in history. Local backup, recovery and history copies deserve the same care as the manuscript.

## World Entries

World entries live under `world/entries/`.

Each entry uses:

- `world/entries/<entry-id>.md`: author-facing worldbuilding prose.
- `world/entries/<entry-id>.json`: category, name, status, aliases, summary, and metadata.

Optional claims live in `world/entries/<entry-id>.facts.jsonl`. Each record identifies its owning entry, predicate, value, source, authority, confidence and optional validity years. A proposed claim may also have a versioned source quotation. An accepted claim can have a limited validity period. Competing values with overlapping dates for the same predicate require review.

Withdrawing an approved fact sets its existing status to `deprecated`. It stays in the same file with its identity, source, timing, connections and other fields. Do not remove the row to resolve a dispute. A changed source quotation does not update the fact. Category and calendar version checks use file contents at review time. Reading a project without a calendar provides in-memory defaults until an explicit save.

Optional within-year positions use integers from 0 through 2,147,483,647. Scene plans and timeline events use `time_order`, fact boundaries use `valid_from_order` and `valid_to_order`, and character knowledge uses `learned_order`. Each position requires its corresponding year or scene event. Missing positions mean unknown. Whole-year requests retain the earlier behavior. These optional fields require no migration from format 1.0.0.

An accepted fact may include an optional `story_context` object. This is an additive field in format `1.0.0`. Each list can contain up to 64 items.

- `known_by` records a viewpoint's world `entry_id` and inclusive integer `learned_year`. An absent or empty list leaves the fact unrestricted. A nonempty list restricts scene evidence to the recorded viewpoints from their learned years onward, within the fact's validity dates.
- `relationships` pairs another world `entry_id` with a single-line `label` of up to 120 characters.
- `caused_by` pairs an `entry_id` with a `fact_id`. Both identifiers are required, even for causes in the same entry.

Missing links, contradictory cause records, cycles and inconsistent dates prevent verified use. Traversal is bounded to 256 linked entries and 4,096 cause edges per check. Complete world revisions and backups preserve these records. The links do not give a model permission to read another entry. Local search vectors are transient and do not change project files.

`world/retired-entry-ids.json` records retired identifiers. Preserve this file when moving a project. Recreating a deleted entry by name receives a new identity.

## Source identity and review

A manuscript reference includes the project, story and chapter IDs. Other references specify a world entry, fact field or event. Passage positions count UTF-16 units in the original text with an exclusive end, alongside the exact quote, neighboring text and a SHA-256 field version. Stored entity links can carry an anchor and a resolution status. Older offsets require verification before reuse.

`ai/continuity-issue-states.json` stores review decisions with their source, evidence key and dependencies. Old ambiguous rows remain available for inspection. The application does not assign them to an arbitrary matching chapter.

## Revisions And AI Artifacts

- `revisions/manifest.jsonl`: revision metadata.
- `revisions/editorial.json` holds optional project-bound annotations, tasks, feedback and passes. Absence means an empty notebook. Writes check the current version and use the save journal. Preserve unreadable files for recovery. Passage references use raw UTF-16 offsets, a source version and a quote. A new match does not silently replace an old reference. Limits include 16 MiB, 5,000 items, 100 passes and 100 changes per batch.
- `revisions/milestones/<uuid>.json` holds one named, integrity-checked copy of a saved story with ordered chapter identifiers, titles and Markdown. Each capture can contain up to 10,000 chapters and 32 MiB of source text and metadata, with 4 MiB per chapter text, 1 MiB per descriptor and 64 MiB per encoded file. History reads at most 128 files or 64 MiB per page. The milestone and manuscript folders each support up to 32,768 entries. These private copies grow with each capture. Both the notebook and milestones travel with project backups and stay out of manuscript exports.
- `revisions/patches/` stores snapshots. Preserve each world revision's `.world.json` companion along with its Markdown. The companion contains the original metadata and fact records. A missing or damaged referenced companion stops a complete restore. Historical notes-only snapshots remain usable.
- `ai/`: conversations, context plans, suggestions, and traces.

AI suggestions must remain reviewable. They must not overwrite Markdown files until the user accepts them.

### Writing guides

The optional `ai/writing-guides.json` library belongs to one project. Existing format `1.0.0` projects start with an empty library. App-managed backups include the file. It can contain private directions, character names and source references. Store independent copies accordingly.

The library accepts up to 100 entries. Writes check the project and the last reviewed library version. Refresh before editing again after an external change. Example passages reference a saved manuscript version and a range of up to 4,000 UTF-16 units. The library does not store a second copy of that prose. A changed draft, excluded source or invalid range can block use until you review the source again. Strict scene filtering requires a single eligible scene. Craft review progress, dismissals and per-request guide choices are temporary.

## Saving and recovery

The project format remains `1.0.0`. Keep both members of each chapter pair and the complete set of world files. Creation chooses an unused identity if a source file already exists. Ordinary editor saves compare the reviewed bytes with the current source files. The lock in `revisions/.editor-save.lock` coordinates application writers. A pending `revisions/.pending-editor-save` contains private before and after text. Opening can finish publication when the affected files still match one of those states. A bound journal can also record a null after-image for an existing world facts companion. This restores a reviewed absence and is distinct from writing an empty file. Recovery rejects deletion of required files and any unbound removal. Reopen in the current version to finish interrupted saves before reviewing another change. Preserve a divergent journal for comparison. A rescue copy keeps it under `.rescue/` outside the automatic replay path.

The per-user `.storywriter/editor-recovery/` directory contains readable private draft records keyed by project UUID, qualified tab and editing session. On Windows this is normally under `LOCALAPPDATA`. A record includes title, text, source version, provenance and origin. New checkpoints can also include the saved ancestor and separate metadata and fact versions for conflict review. For similar versions with a saved ancestor of at least 64 KiB, the private record can store the ancestor as a checked splice against its own complete draft. The splice contains shared prefix and suffix byte lengths, the original middle text and an ancestor digest. No previous snapshot is needed. Invalid splices are preserved for inspection and excluded from automatic recovery. Existing full records remain readable. Moved, cloned and restored projects may have the same UUID, so check the displayed origin before recovery. Legacy records use the old path and have no verified project identity. Keep this directory private. Export and project backup do not include it.

The editor checks the resolved project root and UUID before reconciling a pending publication and again before replacing files. A recovered publication can leave a digest in `revisions/.replayed-<hash>` for recognizing an exact retry. An independent editor can still change a file outside the application lock.

The device-local `save-batches/` directory groups Save All receipts by resolved root and UUID. Each record keeps an operation ID, ordered tab IDs and titles, protected editing sessions, generations, versions, statuses and warning flags. New receipts include a fingerprint of the submitted snapshot for comparison with disk and protected work. Older receipts without this evidence remain uncertain. Draft bodies remain in private recovery storage. Clean batches are removed. Incomplete and partial records remain available for review. A record never authorizes a write after restart.

Workspace state stores tab identities and selection. If damaged, its original bytes are preserved before replacement. The application preferences in the per-user settings file are separate from the project's `settings.json`.

The `trash/retired.json` ledger and `trash/<operation-id>/` directories preserve identities and saved deletion payloads. Each archive contains `item.json` and numbered binary files. Keep them together even after restoration. Interrupted changes use `trash/pending.json`. World identity reservations are also recorded in `world/retired-entry-ids.json`.

Ordinary automatic saves group historical snapshots by target over one-minute intervals. Manual changes, accepted suggestions and restores have separate attribution. New snapshots include integrity information. Older records can lack it. History repair preserves the original index in `revisions/repair/`. History and deleted work may contain sensitive writing and can grow over time.

## Publication settings and editable exchange

Publication keeps project format `1.0.0`. Opening an older project requires no migration. Two optional files participate in the existing save journal and private backup.

- `stories/<story-id>/publication.json` stores edition settings, front and back matter, typography and named layout presets. Output destinations and permission to export world entries are excluded. A concurrent edit invalidates the loaded settings version.
- `revisions/imports.json` stores local receipt fingerprints and created identities. It contains no source path or manuscript body. Creation commits in groups of up to 16 items with matching receipts. Earlier commits survive cancellation and later author edits. Preserve the ledger when moving the project to keep duplicate recognition.

An ordinary editable package has its own version 1 `manifest.json` with format `storywriter-editable`. Each ordered member identifies a kind, title, one-based order, item ID, relative path and applicable story ID or summary. Markdown beneath `manuscripts/` and `world/` is the exact body. Titles and summaries are stored separately so reimport can distinguish an opening heading from the chapter title. Import creates new identities in the chosen target. Facts, scene plans, linked assets, history and settings stay outside this package.

For large selections the outer `manifest.json` has format `storywriter-editable-parts`, version 1 and a part count. Each numbered `Part 00001`, `Part 00002` and subsequent folder is a complete editable package with its own one-based manifest. Select each part separately. The outer inventory contains no input paths. All parts publish together in one new folder.

A single body above 16 MiB that fits the 48 MiB aggregate review budget can use an isolated version 2 editable manifest. Its `chunks.files` lists ordered relative paths, byte counts and SHA-256 digests. The first path equals the entry path. The importer verifies each file and the joined `chunks.sha256` before creating a single proposal. Chunk boundaries preserve UTF-8 and CRLF. Existing version 1 packages remain readable. Keep all parts of a chunked item together. Direct edits require a new verified package or separate loose files.

A compiled book is a separate publication artifact. Its preview is held temporarily in memory and its saved sources are checked again before publication. Keep generated books and editable packages outside the project folder.

## Independent local backups

Choose **File → Back up or restore…** in a project. Save all documents first to include your latest edits. Choose a parent folder outside the project and give the backup a new name, or enable daily copies with generated names. Each successful backup creates a separate folder and leaves older copies in place. Daily backup preferences and the last verified copy's time and folder name live in device-local application storage, keyed by project UUID and resolved source path. They stay outside the project and its backups.

The device also keeps a separate catalog of scheduled copies with source, destination, directory identities, inventory digests and publication state. A pending receipt allows the next check to recognize a verified copy after an interrupted schedule update. Restore uses the backup itself and works without the catalog. A storage review can relocate selected verified copies on the same drive. It does not delete their contents.

Keep these three items together in the backup folder.

- `project/` contains the original project manifest and UUID, manuscripts and links, stories and outlines, world entries and facts, categories, retired IDs, calendar, timeline, review decisions, revisions and verified deleted work.
- `storywriter.backup.json` records the backup version, project ID and each included file’s relative path, byte length and SHA-256 digest.
- `storywriter.backup.sha256` checks the inventory itself for accidental changes. Anyone with access to the backup can read or modify it. Keep it in a trusted location.

The copy leaves out unsaved edits, private draft checkpoints, open tabs, application settings, model credentials, caches, conversations, diagnostic captures, harness runs and exports. Authored files and recovered history are copied byte for byte, including any private text you put in them.

To restore without the original project, choose **File → Restore project backup…** on Home. Select the folder containing the inventory, then choose a destination outside the backup and a new folder name. StoryWriter checks the inventory and the copied files before publishing the new project. It refuses altered files, linked paths inside the copy and occupied destinations. If verification fails, keep the backup intact and try a different copy. After success, use **Open project** to open the new folder.

## Harness Artifacts

Stress-test artifacts belong under `harness/` and generated projects must be marked as test artifacts. They should not be added to normal recent projects unless explicitly opened by the user.

## Cache

`cache/story-memory.sqlite` stores derived search fields and passage boundaries for saved sources. It may contain searchable text, so treat the cache as private. Open buffers are overlaid in memory. Removing the cache while the project is closed preserves author files, revisions and decisions. A later search rebuilds it. A locked or corrupt index can fall back to a direct scan. Exported writing does not include this database. A full project backup should preserve the source files and history together.

## Interrupted editable exports

The device keeps recovery receipts under `editable-export-recovery` in application data. They identify the temporary export directory by path and filesystem identity and describe expected files using digests. They contain no manuscript bodies. Keep this metadata private because paths can reveal project names. Receipts are separate from the project and from completed export manifests. Cleanup requires a fresh review and rejects unexpected files or changed content.

## Private narrative plans

The optional root file `planning.json` contains schema 1, the project ID and three collections under `data`. Reading an older project does not initialize the file. The project format remains 1.0.0. The legacy per-story `outline.json` files are independent and never converted by this feature.

- `overviews` supplement the authoritative story logline with private planning notes.
- `tracks` contain plots, arcs, threads and editable frameworks. An owning story and optional additional stories qualify references. Beats carry their own IDs, scene links, prerequisites and thematic links. Only prerequisites impose an order. Cyclic prerequisites and parent plots are rejected.
- `series` contain an explicit ordered list of stories and reader disclosures. Each disclosure has a stable scene reference, separately authored release text and an optional entry-qualified fact reference. This file contains both future and already released information. Never distribute it as a reader-safe copy.

A link records story, chapter, scene identity and a label for review. The chapter and label cannot independently establish identity. A unique scene can move within a story. Inspect and reassign a reader release after a chapter transfer. Unchanged broken references remain available for explicit repair. A missing or ambiguous reference cannot approve a new link. Existing scene plans and actual prose remain in the chapter pair.

One exact version covers the complete private plan. Saving verifies the resolved project folder and identifier, validates changed sources and publishes through the project save journal. A damaged file blocks replacement. Preserve the original for repair. Backups include this readable file. Publication, ordinary editable exchange and saved manuscript milestones do not reproduce an entire plan. Older app versions may omit newer optional files from backups. Restore with a current release and verify the planning workspace.

New timeline event IDs use a random UUID prefixed with `event_`. Existing IDs remain unchanged. Recreating a title cannot revive a deleted ID. Earlier projects may already contain misdirected references, which cannot be inferred from a matching title. Review those dates manually. Event edits compare the original snapshot. Deletions additionally compare affected references against the reviewed impact. Event writes use the save journal.

Scene previews have bounded, process-local, single-use permission. Restarting or successfully changing the same story requires a new preview. New scene identities include fresh randomness, so an identical assignment after undo cannot inherit a previous link.
