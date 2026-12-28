# StoryWriter performance and scalability audit

Reviewed commit `3bbdfdb` on Windows, 2026-12-27. All projects, world records and edits were synthetic. The original audit below describes that commit. The follow-up records the resulting changes and repeat measurements. All runs used disposable projects.

## Implementation follow-up

### Bounded chapter and world-entry metadata reads

Workspace loading now enumerates and sorts JSON sidecar paths before reading them. Folders with fewer than 32 sidecars stay serial. Larger scans use up to four readers, each at most one result ahead of the caller. The caller drains results in path order, checks cancellation between files and waits for outstanding reads before returning. Existing chapter display order and world category/name sorting still apply. Matching world labels use the sorted file paths to break ties. Invalid chapter metadata still fails the read, while an unreadable world entry is skipped as before.

A Windows debug probe used six fresh directories, each containing 1,000 JSON entries and 1,000 Markdown notes. The serial and bounded readers each ran on three directories, with three repeat scans per directory. Median time for enumeration and JSON decoding on the first scan was 63.1 ms serial and 33.5 ms bounded. The nine repeat scans per reader had medians of 46.3 ms and 32.0 ms respectively. Each trial checked the complete sequence of IDs after sorting. The timing probe ran alongside other builds and used freshly written files that could be in the OS cache. It excludes prose, link resolution, final display sorting and UI work. The earlier whole-workspace figures below measure a different operation.

A second run using the same method measured first-scan medians of 41.0 ms serial and 31.5 ms bounded, with repeat medians of 29.6 ms and 24.4 ms. Run `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib metadata_read_tests -- --include-ignored --nocapture --test-threads=1` to repeat the probe and the cancellation and ordering checks. Timing has no pass threshold. Ordinary test runs skip the timing probe.

### Editor measurements

The production benchmark (`npm run bench:editor`) measured 100 keys in each of three runs per case immediately before and after the editor optimizations. Each number below is the median of the three p95 intervals from keydown to the second animation frame, in milliseconds. The baseline used the same fixtures and build mode. The smaller exploratory samples later in the report use a different statistic.

| Approximate words | Entries | Apostrophe | Before | After |
| ---: | ---: | --- | ---: | ---: |
| 50,000 | 1 | Straight | 10.7 | 10.5 |
| 50,000 | 1 | Curly | 32.3 | 10.7 |
| 200,000 | 1 | Straight | 24.7 | 15.3 |
| 200,000 | 1 | Curly | 454.3 | 17.5 |
| 50,000 | 500 | Straight | 26.2 | 12.0 |

A second run after integration overlapped the Rust suite. All 15 cases met the p95 targets, including 22.5 ms for the 200,000-word curly case and 23.3 ms for its straight counterpart (medians of three p95 values). An individual straight-punctuation sample took 506.5 ms. This measurement includes frame scheduling. Its cause was not isolated and the p95 results are not a guarantee against rare stalls.

A separate deterministic comparison against the original resolver and word-count expression agreed on 2,500 Unicode samples with mixed punctuation, aliases and links. The instrumented production build counted one CodeMirror serialization, one Unicode fold, one scene scan and one word count per edit in the single-entry fixtures. Ten cursor moves caused none of these conversions. The workspace still renders on cursor changes. Markdown fence checks can still scan the prefix, and each changed source may still require work proportional to its length and number of aliases.

In two consecutive browser cycles through 80 chapters, closing each after use, the final tally stayed at 12 inactive snapshots totaling 597,252 UTF-16 source units and one visible tab. The old editor held 81 full states after the first cycle. The new cache keeps history and selection with at most 12 closed texts and two million source units in aggregate. Open tabs are protected separately. These counts do not measure the heap or put a byte limit on undo transactions. Restores prioritize the active tab, read at most four at once and preserve saved order. The desktop now acknowledges a successful tab write with the active ID or null. It no longer reloads the workspace solely for that response.

### Release desktop measurements

| Workflow | Observation after changes |
| --- | --- |
| 500 chapters, 2,500 scenes | First 50 rows were usable in 160 ms, then 50 and 46 ms. All chapters finished loading at 4,084, 260 and 264 ms. The keyboard jump from the first page to the final passage took 100 ms. The original UI waited for every row to mount. |
| Draft recovery and tab restore | Median checkpoint time was 50.2 ms for a 200,000-word chapter and 10.9 ms for one of 500 smaller chapters. Both rejected an older recovery generation and retained the newest draft. Restoring 80 open tabs with the last active took 436 ms through visible active text. Tab acknowledgements were 22 bytes for the sample ID. |
| 100 plan-only changes, 50,000 words | Revision growth fell from 24,690,608 to 144,908 bytes. The original Markdown was identical. The first 20 verified history groups took 3.9–5.2 ms and the chapter-only response took 6.9–7.8 ms. |
| One 200,000-word chapter | Median manual save was 69.6 ms and autosave 64.2 ms. Both still write the guarded source. With 500 smaller chapters those medians were 11.3 and 7.5 ms. Each edited fixture invalidated one saved search field. |
| 25 findings on one chapter | Three grouped checks took 10.5–11.6 ms each. The same findings checked independently took 19.1–23.8 ms per set. Groups share a current inventory but keep separate dependencies and permissions. |
| 100 chapters and 1,000 world entries | First workspace read was 7.18 s. First rare search was 7.37 s and repeat median was 154 ms, reusing all 5,500 saved fields. A common query took 163 ms. Median local preparation for active, story and project scope was 165, 167 and 270 ms respectively. The active preview still transferred about 593 kB of local choices. |

A separate release test stepped through 21 history groups with the keyboard, returned to the newest page and reversed a change. The previous plan returned and the manuscript stayed byte-identical. In the 500-chapter search test, the obsolete request returned a cancellation 12 ms after the stop call. A blank overlay and a same-length external edit each invalidated only their own finding. The next search reflected the disk edit.

### AI review and desktop stability

Review lists show 30 entries per page with a filter and preserve qualified selections across preview changes. The local mock test covered 1,000 choices. A 200-event burst preserved delta order and a duplicate sequence was ignored. Stop discarded a pending frame, and a late event could not recreate progress. The desktop still revalidates the approved scope before sending.

The first two release runs of a stale continuity approval exposed a Windows main-thread stack overflow before inference. Allocating the provider future on the heap after authorization reduced the debug test’s continuity command state from 40,416 bytes to 6,896 bytes. The rebuilt Windows release rejected the stale scene date and accepted only a fresh preview. In the isolated profile, local Gemma 4 12B through llama.cpp took 19.8 seconds to review two synthetic sections. It reported the planted contradiction with evidence in both passages, no missing sections and no unresolved decisions. Private plan markers were absent from the preview and result, and both the manuscript and metadata remained byte-identical. This single manual check measures one workflow on this machine.

**Remaining costs.** First access to many individual files still takes seconds. Requests can stop between files and before cache commit. An operating-system read already in progress must finish. The outline reads up to 10 chapters initially and 24 per later batch, keeps loaded bodies until closed and orders the complete list after loading. The row limit applies to visible scenes. A single chapter may still be large. History still enumerates the revision filenames for each page. The large main frontend chunk remains a build warning. The baseline sections below refer to the earlier source layout and describe the pre-change paths.

### Verification after implementation

Lint and the frontend and Windows release builds passed. The frontend suite passed 482 tests. The Rust core suite passed 533, the harness passed 339 across 36 targets and the performance suite passed 36. These counts overlap. The manual native credential-vault trial stayed disabled. The desktop and compact browser smoke suite passed 30 checks. Its 10 skipped entries were opt-in timing cases, which ran separately in the production benchmark (15 passes across three repetitions). The Windows executable was built with `npm run tauri build -- --no-bundle`. Other operating systems and installer packages were outside this run.

## Original audit and priorities

**Start with repeated work while typing and moving the cursor.** On this machine a single curly apostrophe in a 200,000-word chapter with one world entry moved the median key interval from 23 to 142 ms. In an instrumented build the app reconstructed a full Unicode position map five times per edit, even though the entry name never appeared. Removing every world entry brought that build's median down to 35 ms with the same curly punctuation.

The second priority is keeping navigation and research responsive as a project grows. First access to newly generated files took seconds. Repeated searches still read source files, and the story outline builds every row before the writer can use the full list. A separate issue affects long sessions. After 80 chapter visits and closes, the mounted editor still held 81 states with one tab visible.

| Priority | Author impact | Evidence | First change to investigate |
| --- | --- | --- | --- |
| High | Typing and cursor movement stall in ordinary prose | Five full Unicode conversions per edit, three per cursor-driven workspace render | Share verified mention results and stop rebuilding unchanged extensions |
| High | First outline or search can take seconds | 3.31 s for the first 500-chapter outline command, 7.34 s for first search with 1,000 world entries | Separate the first file read from UI work and make results available progressively |
| High | Closed chapters keep consuming resources | Two caches with different lifetimes and limits | Bound retained closed states by size and preserve undo for active drafts |
| High | A long outline is slow even after files have been read | 0.80–1.53 s to attach 2,500 rows on repeat opens | Render a small accessible window of rows and load passage text on demand |
| Medium | Search, approvals and continuity revalidate overlapping data | 25 independent checks took 75–80 ms for the same source | Share one consistent read per batch, then verify each decision |
| Medium | History and large payloads grow with chapter size | 24.69 MB for 100 date edits without changing prose | Keep verified undo while avoiding redundant full snapshots and reads |

## 1. Editor input and Markdown

The production frontend ran in desktop Chrome with the existing [offline workspace bridge](../tests/e2e/story-memory.spec.ts#L5). The interval runs from keydown to the second animation-frame callback. It includes scheduling and layout, and does not measure the physical display. Each cell reports the median and maximum of 15 keys after two warmups. All insertions were verified. Each world entry had a unique name absent from the text.

| Approximate words | World entries | Punctuation | Start, ms | End, ms | End in source mode, ms |
| ---: | ---: | --- | ---: | ---: | ---: |
| 10,000 | 1 | Straight | 10.2 / 10.9 | — | — |
| 50,000 | 1 | Straight | 10.1 / 13.2 | 10.1 / 11.8 | 10.4 / 11.6 |
| 50,000 | 1 | Curly | 31.3 / 42.1 | — | — |
| 50,000 | 0 | Curly | 12.5 / 15.8 | — | — |
| 50,000 | 500 | Straight | 24.1 / 37.1 | — | — |
| 200,000 | 1 | Straight | 23.1 / 26.0 | 28.8 / 41.1 | 26.8 / 29.0 |
| 200,000 | 1 | Curly | 142.3 / 464.2 | — | — |

[The prior measurements](story-structure-audit.md#implementation-follow-up) used a development server. Treat these as a new baseline. The difference between builds cannot be credited to a code change. At 200,000 words the three slowest curly-punctuation samples were 455, 462 and 464 ms. The cause of individual spikes remains unproven.

[Editor updates](../src/shared/components/ManuscriptEditor.tsx#L396) serialize the document. Windows and mixed endings also require preserving raw separators. [Markdown decoration](../src/features/editor/formatted-markdown-editing.extension.ts#L120) operates on visible ranges but converts the document to a string and scans the prefix for fence state. Source mode saved only 2 ms at the end of the large straight-punctuation sample. Keep the current editor. Optimize the work surrounding it first. Test LF, CRLF, mixed endings, long paragraphs, fenced blocks, composition input, paste, undo and selection offsets before changing the text representation.

## 2. React updates and derived state

A second production build counted calls in memory without changing repository sources. In 17 insertions into the 200,000-word curly-punctuation fixture, the workspace, editor, sidebar, outline and mention choices each ran 17 times. The two chapter rows ran 34 times combined. The scene scanner ran twice per edit, once for [counts](../src/App.tsx#L782) and once for [outline construction](../src/features/editor/outline-navigation.store.ts#L39). Cursor movement also re-ran sidebar and outline components. These are component calls, not a count of DOM replacements.

| Instrumented operation | Calls in 17 edits | Time across 17 edits | Mean per edit |
| --- | ---: | ---: | ---: |
| Mention resolver including empty inputs | 119 | 1,706 ms | 100.4 ms |
| Unicode map inside the resolver | 85 | 1,489 ms | 87.6 ms |
| Word count | 17 | 297 ms | 17.4 ms |
| Scene scan | 34 | 192 ms | 11.3 ms |
| Formatted Markdown decorations | 17 | 11.5 ms | 0.7 ms |

Nested timings overlap. Do not sum them or subtract them from the uninstrumented browser measurement. [Editor extension construction](../src/app/StoryWriterUI.tsx#L1765) depends on callbacks and several view-specific objects. [The editor](../src/shared/components/ManuscriptEditor.tsx#L298) reconfigures compartments whenever those inputs change. Keep callbacks stable, isolate cursor changes, and derive landmarks and counts once per changed document. Retain independent generation checks for saves, recovery and review.

## 3. Project loading and first access

[Workspace loading](../src-tauri/src/services/project_store/project_lifecycle.rs#L96) enumerates chapter metadata, [world records](../src-tauri/src/services/world_store/create_world_entries.rs#L91), calendar and session state. Linked chapters can also require their bodies. [Session restoration](../src/App.tsx#L332) starts all requested tab reads together. These costs scale differently from opening one chapter.

The following release desktop measurements include the JavaScript bridge and response conversion. Each project contained approximately 200,000 words. The first column of timings for each operation is the first invocation in that scenario. The second is the median of the next three. Workspace and active chapter reads preceded the outline.

| Chapters | Workspace, first / repeat ms | Active chapter, first / repeat ms | Outline, first / repeat ms | Outline response, MB |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 3.5 / 2.6 | 22.9 / 22.8 | 23.5 / 21.8 | 0.98 |
| 100 | 13.0 / 12.8 | 3.0 / 2.0 | 739 / 34 | 1.00 |
| 500 | 52.8 / 50.7 | 3.3 / 2.0 | 3,314 / 76 | 1.07 |

**Order matters.** In fresh 100-chapter fixtures, searching first took 815 ms and the following outline took 38 ms. Opening the outline first took 709 ms and the following search took 28 ms. Waiting 3.6 seconds before the outline still yielded 778 ms. Reading the Markdown first from a different process did not eliminate the delay. The first native reader appears to pay much of the cost. No filesystem trace establishes how much came from the OS, process, or application. Do not assume a particular antivirus, disable protection or classify these as cold-boot results.

With 100 chapters and 1,000 world entries the first workspace request took 6.72 s and repeat median was 88 ms. Measure first usable text separately from complete project readiness. Load the active chapter first, bound other tab reads, and let the author see progress, missing owners and recoverable errors. Do not return partial inventories as complete.

## 4. Autosave, recovery and revision growth

The [scheduler](../src/features/editor/autosave.ts#L38) sets a 450 ms idle checkpoint, a 4 s maximum scheduling interval during continuous typing and a 1 s delayed save. Those are scheduling deadlines. A busy UI thread or queued write can delay durable protection. [Draft protection](../src/features/editor/use-draft-protection.tsx#L113) serializes writes per tab and rejects obsolete generations.

| Release command | One 200,000-word chapter | Active chapter in a 500-chapter project |
| --- | ---: | ---: |
| Private checkpoint | 46.6 ms | 6.8 ms |
| Manual save | 65.7 ms | 7.8 ms |
| Automatic save | 61.1 ms | 6.3 ms |
| History growth, five manual saves | 4,872,938 bytes | 12,628 bytes |
| History growth, five automatic saves | 974,590 bytes | 2,528 bytes |

These are five-sample medians for direct writes with a small edit and a valid disk guard. They exclude scheduler delay. The [one-minute milestone policy](../src-tauri/src/services/revisions/revision_history.rs#L71) limited automatic history growth as intended. The [revision writer](../src-tauri/src/services/revisions/revision_history.rs#L172) still stages the previous manifest plus a new row. The [save transaction](../src-tauri/src/services/project_store/atomic_write.rs#L196) locks, checks versions and writes recoverable data. Retain those guarantees. Measure end-to-end checkpoint age, queue length, bytes written and recovery after interruption before changing scheduling.

**Scene history is a different growth path.** Repeatedly changing only the first scene's year in a 50,000-word chapter added 246,320 bytes after one change, 4,937,648 after 20 and 24,690,608 after 100. The Markdown stayed identical. Outline calls went from about 7 ms to 38–42 ms. [History publication](../src-tauri/src/services/document_store/scene_history.rs#L73) stores complete before-images and [history listing](../src-tauri/src/services/document_store/scene_history.rs#L51) verifies and parses each group. Start with lazy, paged history summaries. For any later deduplication, require an explicit compatible storage design, immutable verification, backup completeness, interrupted-write tests and exact grouped reversal. Never silently prune history.

## 5. Story navigation and tab switching

[Reading the outline](../src-tauri/src/services/document_store/scenes.rs#L47) returns all chapter bodies and records. The [React projection](../src/features/editor/story-outline.tsx#L57) overlays drafts, recounts all chapters and reparses their ranges when its tab dependencies change. Every [scene row](../src/features/editor/story-outline.tsx#L365) searches the chapter's records for its title. That last lookup can become quadratic in a chapter where every scene has a plan.

In a separate release UI run, continuing into a 500-chapter project took 290 ms from page reload through the automated Continue action to visible first text. Opening the outline until all 2,500 passage buttons were attached took 1,434 ms, then 800 and 1,534 ms on repeat opens. Jumping by keyboard to the first scene of chapter 500 took 88 ms. Attachment includes automation and scheduling, and is a different measurement from the command-only timings. The active chapter read is already cheap. Prioritize a short path to the first usable row.

Keep a keyed summary per chapter version, index plans by position, virtualize or progressively render long lists, and fetch full bodies for navigation, detailed review and editing. A virtualized list must still support keyboard navigation to the last row, clear accessible names, focus restoration, compact layouts, unavailable chapters and exact quote verification. A deliberately empty draft still overrides saved text.

## 6. Search and indexing

The [panel](../src/features/search/project-search.tsx#L143) waits 160 ms and suppresses obsolete responses. Work that has already reached [the search command](../src-tauri/src/cmd/search.rs#L36) can continue. [Collection](../src-tauri/src/services/search/memory.rs#L34) reads the workspace and eligible text before [the SQLite projection lookup](../src-tauri/src/services/search/cache.rs#L66). The cache reuses normalized text and passage data. [Matching](../src-tauri/src/services/search/memory.rs#L358) still visits fields and counts occurrences for later pages. Opening the cache starts an immediate transaction with a 25 ms busy timeout. Contention and fallback frequency were not measured.

| Project | First rare search, ms | Repeat median, ms | Common query median, ms |
| --- | ---: | ---: | ---: |
| 1 chapter | 17.4 | 9.8 | 18.5 |
| 100 chapters | 26.6 | 20.8 | 23.1 |
| 500 chapters | 80.0 | 78.7 | 83.7 |
| 100 chapters and 1,000 world entries | 7,341 | 166 | 160 |

The first three rows followed outline reads. The last row followed workspace loading with unread world notes. The rare term had one manuscript occurrence and one additional world occurrence in the final fixture. The common manuscript query had 20,000 matches. The last fixture used a common term in 1,000 notes. Results were limited to 20 per page. With 500 chapters, requesting page two still took 82–83 ms. After one body edit, 2,499 out of 2,500 fields were reused and just one was reindexed. The world fixture reused all 5,500 fields on repeat searches. These measured cache hits explain why replacing SQLite alone is unlikely to address the remaining cost.

Add cancellation that reaches the worker, bounded concurrency, and measures of read, projection, matching and queue time. Evaluate an incremental inventory with explicit invalidation for external edits, restore, deletion, moves and same-size changes. Keep draft overlays out of persistent indexes and retain an authoritative fallback if the cache is missing, locked or corrupt. Preserve occurrence order, accurate totals, source ownership, cutoff rules and Unicode offsets.

## 7. Story memory and continuity

[The mention resolver](../src/features/context/inline-entity-links.store.ts#L65) scans for each name and alias. If any character is outside ASCII, [foldOriginal](../src/features/context/inline-entity-links.store.ts#L19) lowercases every scalar and builds two growing arrays mapping emitted positions to original UTF-16 ranges. The [editor decoration](../src/features/context/inline-entity-links.extension.ts#L84), [mention choices](../src/features/context/entity-mention-choices.tsx#L47) and [context suggestions](../src/features/context/automatic-context-suggestions.store.ts#L26) have independent uses for the same occurrences. The trace counted 85 full conversions over 17 edits, processing about 84 million input code units. A separate ten-arrow trial produced 33 conversions across 11 workspace calls with no content change.

Compute one result per qualified owner, text generation, world alias version and explicit-link version. Share it across consumers. Prefer sparse offset corrections for actual length changes, with tests for expanding lowercase forms, combining marks, non-Latin scripts, emoji, repeated names, overlap and unresolved links. A literal ASCII-only shortcut would leave ordinary smart punctuation slow. For large catalogs compare one multi-pattern pass with per-label scanning. Never change which names resolve for the sake of speed.

[Audit freshness](../src/app/use-audit-freshness.ts#L21) revalidates verified issues after 180 ms, on focus and before actions. It launches a validation per issue. Each [validation](../src-tauri/src/services/search/memory.rs#L411) collects a fresh inventory with restricted sources. In the 500-chapter fixture, 25 concurrent single-anchor commands took 75 and 80 ms. Two calls passing all 25 copies together took 29 and 27 ms. This deliberately measures maximum overlap. Real findings may share fewer sources. Batch validation with independent issue and dependency results, keep action-time checks, and discard stale completions.

## 8. AI preparation, streaming and cancellation

All timings below stop at [request preparation](../src-tauri/src/services/ai_harness/disclosure.rs#L434). The synthetic profile used a 32,768-token limit and no inference. The author-facing preview includes omitted source choices. Response bytes below are the JSON size of local review data, not prompt size or bytes sent to a provider.

| Project | Active scope, median ms | Story scope, median ms | Project scope, median ms | Active preview size |
| --- | ---: | ---: | ---: | ---: |
| 100 chapters | 12.7 | 23.8 | — | 31.9 kB |
| 500 chapters | 45.8 | 93.4 | — | 157.5 kB |
| 100 chapters and 1,000 world entries | 158.6 | 170.6 | 302.8 | 593.2 kB |

The large world fixture had one included row and 2,099 omitted rows in active mode. These rows include separately selectable source kinds. A single 200,000-word chapter produced a blocked preview in both tested scopes and is excluded from the ready-preview comparison. [Scope resolution](../src-tauri/src/services/ai_harness/memory_scope.rs#L277) builds a catalog and repeatedly searches workspace vectors. [Authorization](../src-tauri/src/services/ai_harness/disclosure.rs#L619) reconstructs the projection and checks the digest before dispatch. Keep that check. Index owners per snapshot, separate the discovery list from the disclosure summary, and load long lists on demand without hiding exclusions, blockers or pins.

[Model transport](../src-tauri/src/services/ai_harness/model_client.rs#L325) checks cancellation while decoding chunks. [Operations](../src-tauri/src/services/ai_harness/operations.rs#L199) race a shared deadline and cancellation against active work. [UI listeners](../src/features/ai/ai-operation.ts#L493) publish each accepted event. High-frequency UI updates are a plausible cost, not a measured bottleneck. Replay synthetic event bursts and a stalled stream before considering frame-based display updates. Preserve ordered text, immediate Stop, late-event rejection, preview expiry and the prohibition on automatic edits. Live throughput, first token latency and model memory remain unmeasured.

## 9. Memory and long sessions

The [mounted editor's map](../src/shared/components/ManuscriptEditor.tsx#L146) and the [history snapshot map](../src/shared/components/ManuscriptEditor.tsx#L434) have different lifetimes. Only the latter has the 64-entry cap. A disposable build counted both at the cache insertion point. Each cycle opened a different clean chapter then closed it, returning to the original tab. The second column is the last insertion observed on each return.

| Chapters visited and closed | Editor states | History snapshots | Text units in editor states |
| ---: | ---: | ---: | ---: |
| 1 | 2 | 2 | 54,739 |
| 20 | 21 | 21 | 1,000,380 |
| 40 | 41 | 41 | 1,995,800 |
| 60 | 61 | 61 | 2,991,220 |
| 80 | 81 | 64 | 3,986,640 |

This demonstrates retention across tab closes while the editor remains mounted. It does not establish a process-wide leak, exact heap cost or growth after unmount. The document lengths are logical UTF-16 units. CodeMirror can share storage. The run used distinct documents, one visible tab after each cycle and no dirty work.

Define an explicit budget for closed documents, track both entries and estimated size, and release stale project references. Keep active drafts, pending saves, recovery records and required undo state safe. Verify reopening unchanged and externally changed files separately. Repeat with large edits, repeated reopen cycles and project switches. Measure retained heap after settling and memory for the complete WebView process group before setting a memory ceiling.

## 10. Desktop architecture and IPC

The [project commands](../src-tauri/src/cmd/project.rs#L81) and [editor writes](../src-tauri/src/cmd/document_store_edit_manuscript_text.rs#L17) are synchronous Rust handlers. [Scene reads](../src-tauri/src/cmd/scenes.rs#L7), search and [AI preparation](../src-tauri/src/cmd/ai_operation.rs#L20) already delegate blocking work. Instrument command queue time and UI heartbeat before moving more work. Keep project write ordering and version guards intact.

[Tab persistence](../src/App.tsx#L546) already debounces for 75 ms and skips superseded requests. The [backend](../src-tauri/src/services/project_store/project_lifecycle.rs#L377) rereads the workspace and returns it. The caller only records success. Alternating the active tab in a 500-chapter project took 64–79 ms per command and returned 212,975 JSON bytes. An acknowledgement containing the saved identity and version is a low-risk place to reduce work after checking all callers.

The release build produced a 1,152.98 kB main JavaScript chunk (366.42 kB gzip), 149.47 kB of CSS and two small dynamic JavaScript chunks. The build warned about chunk size. A separate build's module inventory pointed to application code, CodeMirror, React DOM and Lezer as the largest contributors. Measure startup on the actual desktop before splitting infrequently used views. A smaller bundle will not remove repeated full-document scans.

## Proposed delivery order

1. **Make the measurements repeatable.** Add offline release-frontend fixtures and opt-in release desktop benchmarks. Record build, machine, sample size, first use, warm p50/p95, worst delay, bytes and counts. Add deterministic checks for redundant work in regular CI. Keep machine-specific timing thresholds out of ordinary unit tests.
2. **Protect typing and navigation.** Share mention and boundary results, stabilize editor inputs, isolate cursor updates and bound dormant editor state. Verify Unicode and Markdown correctness before and after. Retain active undo and recovery behavior.
3. **Reduce whole-project work.** Measure first reads, make large outlines usable progressively, return small session acknowledgements, page history and add cancellation for superseded search. Keep canonical Markdown, JSON and JSONL authoritative. Keep every derived index disposable.
4. **Scale review.** Batch evidence reads, reduce repeated catalog scans, measure synthetic streaming and preserve fresh approvals. Revisit snapshot storage only with explicit backup, integrity and recovery tests.

### Candidate acceptance checks

These are proposed engineering targets for the reference machine. Establish variance over at least three runs and 100 samples before setting a release threshold.

- Unchanged cursor movement performs zero full-document mention conversions. An edit creates at most one shared full-text mention projection per version. The 50,000-word punctuation pair should both reach p95 below 25 ms and the 200,000-word pair below 60 ms. Include a large alias catalog and repeated actual matches as separate stress cases.
- Reopening a 2,500-row outline should show a keyboard-usable initial range within 200 ms. An unavailable chapter stays visible, totals distinguish partial from complete results and jumping to the last chapter resolves the exact source.
- After reaching the chosen closed-state budget, two more cycles of 80 different chapters must show bounded state counts and retained memory, with active and dirty tabs preserved.
- A warm search must match a fresh scan after edits, external replacement, recovery, deleted owners, date changes and empty overlays. Rapidly changing the query must stop obsolete work and publish only the current results. Batch evidence checks must produce the same decisions as independent checks.
- A change to a plan, supporting fact, profile or open buffer invalidates the appropriate approval. Stop during a stalled stream blocks every later suggestion. Save conflicts, interrupted journals, grouped reversal and recovery must remain lossless.

### Reproduction and verification

- Windows, Intel Core i9-14900HX, 32 logical processors, approximately 32 GiB RAM. The desktop measurements used a release Tauri executable with the bundled frontend, isolated app data and a disposable WebView profile. The browser used a production Vite preview at 1440 × 1000 and a synthetic Tauri bridge. No real manuscript, private model output or credentials were used.
- For editor trials, repeat a ten-word sentence ten times per scene, separated by blank lines and a standalone Markdown break. Use 100, 500 or 2,000 blocks. Add one straight or curly apostrophe to the first line. Change only the entry count or punctuation in each paired comparison. Press a letter at the start or end and record two animation frames. Repeat with in-memory counters on resolver, folding, boundaries, counts, decorations and component bodies. Inspect result equality and avoid double-counting nested timers.
- For desktop trials, divide 2,000 hundred-word blocks evenly over 1, 100 or 500 chapters. Add unique chapter markers, a trailing passage per chapter and a unique lookup term in the final passage. For the world trial, add 1,000 JSON records with short Markdown notes, one containing the same term. Use a fresh project for each order comparison. The native commands were timed externally around WebView invocation, including automation and serialization. JSON byte counts are estimates from reserialization. These are small local samples, not cross-platform guarantees.
- The release build succeeded. `npm run test:perf` passed 35 tests. Existing debug observations were 30 ms for project open plus workspace, 20 ms for document save, 142 ms for search, 111 ms for context assembly and 150 ms for the deterministic stress case. The [search guard](../src-tauri/tests/search/search_perf.rs#L5) calls the older `search_project` service. The current [UI](../src/features/search/project-search.api.ts#L36) calls `search_story_memory`. The [context guard](../src-tauri/tests/context/context_assembly_perf.rs#L5) also does not time the full approval workflow.
- `npm run test:harness` passed 339 Rust tests across 36 targets. The targeted browser run of `ai-review.spec.ts` and `story-memory.spec.ts` passed eight checks across desktop and compact Chrome. These suites overlap and do not establish a timing guarantee. The full release gate, live inference, long-duration heap profiling, slow storage and other operating systems were outside this audit.
