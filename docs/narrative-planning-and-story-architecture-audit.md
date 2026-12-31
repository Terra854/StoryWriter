# Narrative planning and story architecture audit

StoryWriter · main at 0cb4ecb · pre-design audit

**Recommendation.** Fix event identity and stale writes before adding new timeline consumers. Then make the first useful workflow following a promise across a manuscript. An author should be able to record a promise before drafting, attach it to two scenes, move one, inspect a broken link, and optionally open a revision task. That workflow tests the foundations for plots, arcs and series without requiring ten new screens.

## What I reproduced

The desktop checks used the local debug app with isolated application data, a disposable project and real Tauri commands. They exercised the command boundary directly. The scenarios below did not use live models or author projects.

| Risk | Reproduction and observation | Required regression case |
| --- | --- | --- |
| Blocker · deleted event identity | Created Siege in year 100, order 3. Both a story anchor and a scene referenced its ID with +2 years. Deleting Siege left those references unresolved. Creating Siege in year 800 reused event_siege. The unchanged references now calculate 802 instead of 102. | Recreate a title after deletion, including slug collisions. Both old links must remain unresolved through reopen and backup restore until explicitly repaired. Renaming an existing event should preserve identity. |
| Blocker · lost timeline edits | Saved year 850, then submitted an older event snapshot with only a new title. The second save succeeded and reset the year to 800. A delete by ID also removed an event after a newer description was saved. An equivalent stale story metadata update was correctly refused. | Two independent readers change the same event. Reject stale update and deletion, retain the newer bytes, display a refresh path, and reject a substituted project folder. |
| Design constraint · scene identity | Two written scenes initially returned no scene plans. After assigning two plans, merging retained the first ID. Splitting again at the old boundary produced a fresh second ID with no title. A new unwritten plan had an ID and a null scene index. | Never retarget the second scene's links by position. Offer reviewed repair or recovery from history. Distinguish a future scene from a detached old plan. |
| Design constraint · series scope | A second story with an earlier story year received display order 2. Both stories had a chapter named chapter-1 internally. | Preserve both owners after reopen, search and restore. A prequel can precede book one in world time while following it in reading order. |
| Advisory only · thread detection | Ran the production craft index on synthetic passages. A promise to recover a crown followed by a dentist fitting a crown produced “Possible payoff”. Returning the stolen diadem to its queen produced “Unresolved thread?”. An implicit key setup and a Spanish promise produced no thread. | No observation should close a thread. Authors can record missing setups, choose multiple payoffs, defer a reveal to another book or deliberately leave it open. |

The two timeline defects are separate. A unique new ID cannot prevent a stale writer changing a live event. A version check cannot by itself identify a different event that reused a deleted ID. Use immutable non-reused IDs for new events, preserve existing IDs, check project identity and the reviewed version under lock, and preview affected references before deletion. Existing aliases may already be indistinguishable. Do not guess at historical repairs.

**Source trail.** `src-tauri/src/services/world_store/timeline_events.rs:33–119,228` derives IDs from the title and current inventory, replaces an event by ID, and deletes by ID. `src/App.tsx:1464–1498` and `src/features/world/timeline-events.api.ts` deliver those operations. Compare `src-tauri/src/services/document_store/story_metadata.rs:23–76` and the owner-bound approval in `scene_history.rs:321–383`. The year calculation is shared conceptually by `src/features/editor/scene-time.ts` and `src-tauri/src/services/ai_harness/scene_scope.rs:157–182`. I verified the changed reference and calculated date, not a live model disclosure.

## Ten-area assessment

### 1. Story planning · high

Story metadata already stores title, kind, status, logline, timeline anchor and display order. The UI describes the logline as a working premise. Scene details include a private synopsis. There is no dedicated record for a story's central conflict, stakes, desired ending, themes or competing alternatives.

Keep the logline authoritative. Add optional private planning fields and references to supporting scenes. A proposed ending must stay separate from established world facts. An empty plan should have no effect on drafting. Verify that changing the story title preserves the plan, and changing the plan leaves chapter bytes, publishing and ordinary model previews alone.

Evidence in `src-tauri/src/models/story.rs`, `src/app/StoryWriterUI.tsx:2718–2823` and `src/features/editor/scene-plan.tsx`.

### 2. Plots and subplots · high

The outline supplies narrative order and fact connections support causes. Neither represents a plot that spans chapters, branches into two subplots or converges with another plot. Editorial tasks describe work to do. Completing one does not resolve a fictional conflict.

Give a plot a purpose, state and ordered beats. Allow a scene to serve multiple plots and a beat to exist without prose. Distinguish a prerequisite from a thematic connection. Check cycles only on links that actually require precedence. Test two intersecting plots, a reversed reveal and a missing scene with the original intent still readable.

Evidence in `src/features/editor/story-outline.tsx`, `src-tauri/src/models/world_fact.rs` and `src-tauri/src/services/editorial/validation.rs:119–139`.

### 3. Character arcs · high

Scene POV, participants and locations all draw from the same world entries. Accepted facts can state who learned something and when. Current advice can discuss a character's development, but there is no durable sequence of motivations, decisions, setbacks or changes. A world entry in a participant field is not necessarily a person. A textual mention does not establish presence.

Let the author choose a world entry, define an arc and link intended or observed turning points to scenes. Keep planned motives distinct from canon. Show unassigned and missing people explicitly. Test a renamed character, a group viewpoint, a participant with no dialogue, a mention offstage and a deliberately flat arc.

Evidence in `src/features/editor/scene-plan.tsx`, `src-tauri/src/services/document_store/scene_records.rs:273–324`, `src-tauri/src/services/world_store/fact_policy.rs:156–188` and `src/features/editorial/advice.ts`.

### 4. Narrative timeline · blockers above, then high

The app already has a project timeline, story anchors, exact years, event offsets, optional within-year order, date-aware search and viewpoint filtering. The missing feature is a coordinated view of manuscript sequence and world time. The event editor preserves an existing relative mode but does not offer it as a new choice. Scene offsets can already reference exact events.

Show both orders side by side. Ties and unknown dates need explicit groups. A flashback is valid. Dragging a card along one axis must never silently change the other. Direct helper probes confirmed duplicate legacy title references resolve to unknown, ID references resolve correctly, and a +2 year offset inherits the event's order unless overridden. Show that inherited value. Test ambiguous dates, zero order, approximate events, overflow and repeated titles.

Evidence in `src/app/StoryWriterUI.tsx:4870–5220`, `src/features/world/timeline-events.store.ts`, `src/features/editor/scene-time.ts` and `src-tauri/src/services/ai_harness/scene_scope.rs`.

### 5. Storyboard · high

The outline already supports scene details, planned scenes, drag and keyboard organization, previews and reversible changes. It reads ten chapters first and up to 24 at a time thereafter. It accumulates full chapter bodies. Copying that approach into an always-mounted, multi-book board would make memory scale with manuscript size even when cards are off-screen.

Offer a card view of the existing outline. Keep private board arrangements separate from manuscript moves. Request lightweight summaries, page cards, load full prose only for inspection, and reuse the reviewed move command for actual changes. Block ambiguous, stale or dirty targets. Verify keyboard parity, focus after a move, a destination off-page, closed panels and cancellation on project change.

Evidence in `src/features/editor/story-outline.tsx:84–127,185–225,308–324,614–653`, `src-tauri/src/services/document_store/scenes.rs:89–144`, `scene_edits.rs:61–132,169–181` and `scene_history.rs:288–306`.

### 6. Narrative frameworks · lower priority

Prompt templates and writing guides are instructions for writing assistance. They do not represent an author's story beats. The stress runner's story-quality and scenario records are test inputs. They should never become the default plan for an author.

Start with editable beat lists. Offer optional templates only after custom beats work. Applying one should create an independent editable copy, preserve existing links and never generate manuscript text. Test partial use, repeated application, removal and abandoning a framework while retaining scenes.

Evidence in `src/app/StoryWriterUI.tsx:5435`, `docs/project-format.md` under Writing guides, and `src-tauri/src/services/stress_runner/long_form_generation.rs:1119–1141`.

### 7. Setups and payoffs · high, first end-to-end workflow

The craft worker collects up to 80 tentative setups from English cues and checks for a later keyword. The results have useful passage evidence. Saving a task preserves review work, but no durable author decision records a promise's narrative state.

Support many setups, clues and payoffs for one thread. Give the author explicit states such as open, partial, resolved, deliberately open and abandoned. Permit a planned payoff before drafting. A removed passage should mark the evidence for review without silently changing the author's decision. Test the crown examples above, a payoff in the same scene, overlapping threads, a misleading clue and a later volume.

Evidence in `src/features/editorial/craft-index.ts:49–54,162,223–237,279–285`, `craft-session.ts` and `src/features/review/queue-source.ts`.

### 8. Character relationships · medium

Accepted facts already carry directed, named links to other entries, knowledge dates and entry-qualified causes. Relationship labels inherit the fact's validity and authority. They do not independently describe a history of changing attitudes. A knows B does not imply B trusts A.

Build a dated, filterable list from existing facts first. Allow an optional graph with the same accessible list and source navigation. Keep proposed developments visibly separate. Do not automatically add inverse edges, infer a betrayal or send linked entries to the model. Test conflicting perspectives, an expired alliance, a hidden competing fact and a deleted target.

Evidence in `src-tauri/src/models/world_fact.rs:6–72`, `src-tauri/src/services/world_store/fact_policy.rs` and `src/features/world/fact-connections.tsx`.

### 9. Narrative analytics · medium

Readiness measures chapter counts, words, scenes and grouped revision activity. Craft review measures scene length, repetition and estimated dialogue. Neither establishes the quality of pacing or character development. The current craft session takes up to 500 chapters and 4,000 scenes. Readiness has separate chapter and byte limits.

Report counts for authored POV, participation, plot coverage, gaps between appearances and unresolved threads. Show the denominator, missing assignments, stale links, exclusions and whether the source was saved or in memory. A valid result might read “3 of 8 tagged scenes use Mara's POV, 12 scenes untagged.” Do not treat those twelve as another viewpoint. Keep written and planned scenes separate. Check blank drafts, canceled scans and limits. Benchmark the board open and closed against the prior 200,000-word fixture, including slowest frames.

Evidence in `src-tauri/src/cmd/editorial_metrics.rs:30–33,153–172,220–258`, `src/features/preflight/snapshot.ts` and `src/features/editorial/craft-index.ts:117–131`.

### 10. Series management · establish boundaries now, expand later

A project contains multiple stories and shared world entries. Story display order is assigned on creation. Search can filter manuscripts by story. Supplying story filters also excludes the shared world entry branch. Strict scene checks consider dates and viewpoint. A fact can be historically true and known to a character long before the reader should learn it.

Make series membership and reading order explicit and optional within one project. Track disclosure by book and scene independently of world dates. Establish the reader boundary before ranking evidence or constructing model context. Check shared facts, titles, previews, pins, summaries and the current chapter. Warn about unfiltered active prose. Keep broad author research available. Do not claim spoiler protection for existing projects with untagged information.

Test a prequel published second, two unrelated stories sharing a world, repeated chapter IDs, a later revelation about an earlier event and a conflicting pin. Confirm a restricted search cannot disclose later evidence in snippets or counts. Defer cross-project synchronization.

Evidence in `src-tauri/src/services/document_store/create_stories.rs:29–55`, `src-tauri/src/services/search/memory.rs:105–120,258–276`, `src-tauri/src/services/ai_harness/scene_scope.rs:186–212` and `src-tauri/src/services/milestones.rs:371–378`.

## Storage and integration decisions

1. **Preserve existing files.** The ordinary project initializer creates `outline.json` as an array. A generated stress project uses an object at the same path. Neither is a safe universal schema. Do not overwrite either. Use a separate optional versioned planning document outside manuscript folders, with explicit project and story ownership. Keep existing projects readable without automatic conversion. Verify older versions and backup behavior before assuming format 1.0.0 is sufficient.
2. **Make new files recoverable.** The journal and backup inventory both enumerate allowed paths. A new file needs explicit handling in both. Exercise interrupted writes, two writers, malformed records, read-only projects and a restore without the original folder. Verify private plans stay out of ordinary exchange, publications, traces and model requests. A saved manuscript milestone currently cannot restore an entire plan.
3. **Link to the right thing.** Use project and story identity plus a verified persistent scene ID. Keep the last known chapter and passage as repair evidence. Recheck uniqueness on moves, copies, restores and edits. Never treat an index, title or matching sentence as identity. Mint an ID only during an author-approved write. Keep planned, attached, detached and disputed work distinct.
4. **Keep authority separate.** A plan describes intent. A fact describes accepted canon. A passage shows what is written. A review task describes work. Link these records explicitly. Deleting one should not silently alter another. AI suggestions remain optional and subject to review.

Storage evidence in `src-tauri/src/services/project_store/project_lifecycle.rs:867`, `atomic_write.rs:319`, `backup.rs:140–177,240–245`, `src-tauri/src/services/document_store/scene_records.rs:90–159,330–372` and `docs/story-structure-audit.md`.

## Recommended delivery sequence

| Phase | Deliverable | Exit test |
| --- | --- | --- |
| A | Protect timeline edits and establish scene links, ownership, recoverable storage and disclosure rules | Recreate Siege, reject both stale operations, move and merge linked scenes, recover after interruption, and restore to a fresh folder. |
| B | Story overview, plots, character arcs and explicit setups and payoffs | Follow one promise from an unwritten plan to two scenes and a review task. Reopen with the model offline. |
| C | Storyboard and coordinated timeline | Reorder prose through preview and undo. Change a date independently. Support keyboard navigation and large stories. |
| D | Relationship history, coverage reports and optional frameworks | Trace every count and relationship to a source. Show omissions. Remove a template without changing prose. |
| E | Within-project series views and disclosure checks | A prequel can appear later in reading order. Restricted views and model previews exclude unrevealed material. |

If delivery needs to be smaller, ship A and B first. Design for multiple stories immediately. Postpone elaborate graph editing, a large preset library and automated narrative interpretation.

## Pre-change verification

- 77 frontend tests passed across 14 files covering outline, scene plans, boundaries, chronology, timeline controls, world facts, craft analysis, review queue, metadata and readiness.
- 55 Rust integration tests passed across ten targets covering story creation and metadata, scene boundaries and structure, outline navigation, publishing, search, time-aware world state, word counts and chronology.
- 40 Rust library tests passed covering fact connections, scene scope, structure and history, editorial storage and metrics, backups and search.
- Desktop command probes and direct TypeScript checks are described above. The passing baseline tests do not cover the two newly reproduced timeline failures. Add regression tests before implementing fixes.
- This was a focused audit. It did not run the full release suite, benchmark a new board, exercise every UI control or call a live model. These results describe the baseline before implementation.

## Implementation and verification

Open [Narrative planning](author-workflows.md) from the Story menu or command palette. The planning workspace brings the ten areas above together. Plans are optional, private, versioned [project files](project-format.md). The timeline and storyboard continue to use their existing sources of truth. See [functional limits](functional-limitations.md) for scan budgets and reader coverage.

The isolated desktop checks used a disposable project with two scenes. Deleting an event surfaced both affected references. A replacement with the same title did not take over either reference. Stale edits and deletes were rejected. A saved promise survived a reviewed move and undo. The resulting manuscript matched the original text, including line endings. An independent backup restored the plan and its editorial task. A manuscript-only Markdown preview excluded private planning and release text.

At the first scene, reader search withheld a later reveal. At the second scene it became available. A manual local Gemma 4 run used one explicitly approved release, with no private notes or future releases in the request. The reply offered no write action. Automated tests use synthetic fixtures and require no running model.

On the final desktop build, changing a scene after approval invalidated the request before dispatch, with no increase in local model prompt tokens. A second book shared a beat and the same chapter identifier with the first. Its earlier in-world date did not expose its release until the reader selected the second book.

The full suite passed with 721 native tests, 76 desktop and compact browser checks, and the offline harness. Six optional native probes were ignored and 38 opt-in browser benchmarks were skipped in smoke. A separate frontend run after sanitizing advice errors passed lint, all 782 tests and the production build.

Six production browser trials used a dense 200,000-word manuscript with CRLF line endings, 500 entries and 300 keystrokes per trial. Two-frame p95 was 30.3, 33.3 and 29.2 ms in the standard editor and 23.9, 23.0 and 23.4 ms in the editorial variant. All met the 100 ms target. Three trials had individual outliers near half a second, up to 508.3 ms. The longest samples in those trials overlapped checkpoint starts. This is a correlation from a browser fixture with a simulated desktop bridge. It does not measure native disk latency or establish causality.
