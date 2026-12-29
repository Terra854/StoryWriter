# Batch 3 audit of saving, recovery and scalability

Reviewed StoryWriter at `73e62e3` on Windows. This is a pre-implementation assessment of five author workflows. All projects, drafts, directories, settings and metadata used in the experiments were synthetic. Source links refer to the reviewed revision.

The findings below describe the original failures. See [Batch 3 implementation and verification](#batch-3-implementation-and-verification) for the changes and remaining limits.

## Decision

**Protect the author's choices before automating retries or cleanup.** Save All can write a draft marked for discard. A recovered draft can be offered a merge against the wrong ancestor. A second backup can make the first one fail verification. The existing tests pass alongside these problems.

| Order | Work | Release condition |
| --- | --- | --- |
| 1 | Save All, project identity and recovery | Only intended project, tab and generation combinations can be written. Every committed, pending and failed write is distinguishable after restart. |
| 2 | Conflict review and worldbuilding | Reload, merge and pin preserve the author's current files, choices and metadata. |
| 3 | Backup destinations and storage management | Prove which copies belong to this schedule before offering any removal. Protect existing copies. |
| 4 | Semantic retrieval and evidence freshness | Reuse unchanged saved passages without reusing stale permissions or scene decisions. |
| 5 | Opening and long-chapter editing | Measure first usable text, repeat scans and worst-case editing independently. |

The fifth area can proceed alongside correctness work. The ordering reflects dependencies and risk to writing, not implementation effort. **Observed** below means a disposable experiment reproduced the behavior. **Review** identifies a risk or constraint from code inspection. Proposed gates are future tests.

## 1. Save All and recovery

[App save coordination](../src/App.tsx#L858) checkpoints every submitted dirty tab before starting sequential writes. A failed checkpoint prevents the batch from writing. A failed project write stops the remaining writes. The [batch report](../src/App.tsx#L2469) exists in React state. Retry starts a fresh scan of all dirty tabs. A persistent conflict can repeatedly block later chapters, and the report disappears on restart. Recovery currently discovers drafts as individual tabs open.

### Observed failures

| Probe | Actual result | Required behavior |
| --- | --- | --- |
| Edit two chapters. Choose Close project, then Discard and continue for the first. Focus Cancel on the second prompt and press Ctrl+Shift+S. | The real workspace sent both changed bodies to the simulated native save command, including the discarded one. | Block saves during pending close decisions at both command and execution boundaries. Preserve cancellation of the close itself. |
| Hold a manual save of version 1. Type version 2, invoke Save All and wait for its checkpoint. Type version 3 before releasing the first save. | The two writes contained versions 1 and 3. The batch returned success. | Recheck the queued generation after waiting. Report later typing separately and reschedule its autosave. |
| Save A and B. Edit A again while B is still writing. | The batch returned true and reported A saved while the UI still showed one dirty tab. | Reconcile the complete final tab set before reporting success. Distinguish the saved snapshot from newer edits. |
| Change only the project manifest UUID after reading a chapter. Submit the original disk version and matching chapter IDs. | The guarded write succeeded under the replacement identity. A manual backup also copied a different project placed at the original path. | Bind the writer's expected project UUID and resolved root to saves and manual backup. Verify before recovery can modify files and again before publication. |
| Prepare a two-file save journal and publish only the body. Read, then retry the same save with the original version in the same process. | The read returned the new body and old title. Retry replayed the metadata, then reported a conflict even though the intended title and text were on disk. | Read a consistent snapshot or show a recovery state. Reconcile prior work by operation and verified after-images before retrying. |
| Read a world entry. Add an unrelated malformed story descriptor. Submit a valid guarded note update directly to the service. | Notes were committed. The subsequent workspace refresh reported a parse error. Retry with the original guard conflicted. | Return the committed version separately from refresh warnings. Preserve one revision and one acknowledgement. |

The keyboard test used the real browser shell and a simulated desktop bridge. The next two tests exercised the App callbacks with deferred responses. The remaining tests called native services on disk. The malformed descriptor was introduced after the entry read, isolating the [post-commit refresh](../src-tauri/src/services/world_store/edit_world_entries.rs#L216). The interrupted publication simulated a file boundary, not a power failure.

### Review and implementation gates

- [Save queue](../src/App.tsx#L958), [batch](../src/App.tsx#L1069), [close decisions](../src/App.tsx#L2211) and [keyboard dispatch](../src/app/StoryWriterUI.tsx#L8073) need one admission rule. The [autosave timer](../src/features/editor/autosave.ts#L31) can fire while a batch blocks it. Test delayed and focus-change saves with no later keystroke. Report failed checkpoint cleanup independently of successful disk writes.
- Save a private, durable batch record before the first canonical write. Bind operation and project identity, ordered targets, expected versions, draft session and generation, and committed versions. Reuse protected draft storage for text. After restart show unfinished work even for closed or missing tabs. Require review when versions diverge. Let the writer retry unaffected targets without reapplying completed ones. The separate [native bulk API](../src-tauri/src/services/document_store/save_and_save_all.rs#L25) can return only an error after a successful prefix. Align its semantics or retire it if unused.
- [Journal publication](../src-tauri/src/services/project_store/atomic_write.rs#L319) checks the destination before writing and syncing a temporary file. An independent writer can still change it before replacement. Inject an edit during that interval, including on Windows retry. Narrow the race and preserve divergent bytes. Do not promise that an app lock excludes external editors.
- [Recovery enumeration](../src-tauri/src/services/document_store/draft_recovery.rs#L93) stops on a damaged session. Test one valid and one damaged checkpoint, preserve both and surface healthy recovery choices with a warning.

## 2. Multi-range conflicts and world entries

**Observed.** Restore a draft with an older disk version and last line `C-local` after reopening on `A / B / C-external`. Change the disk again to `A-new / B / C-external`. After a save conflict, Compare offered `A-new / B / C-local`. With an actual common ancestor of `A / B / C`, both sides changed the last line. The preview would discard the external choice if adopted. No automatic write occurred. The [checkpoint](../src/features/editor/edit-manuscript-text.api.ts#L37) lacks that ancestor, and [draft adoption](../src/App.tsx#L482) can pair the earlier version with the later saved body.

**Observed.** Discard edits and reload issued zero additional reads after comparison. The App marked the reviewed snapshot clean despite a newer response prepared at the bridge. [Reload](../src/features/editor/use-draft-protection.tsx#L282) clears the checkpoint before final tab checks. Re-read the reviewed owner, version, title, content and links before accepting. Clear only the reviewed checkpoint once adoption succeeds.

**Observed.** Pinning an entry containing an extra JSON property removed that property. [Pinning](../src-tauri/src/services/context/pin_context_entries.rs#L34) rewrites typed metadata outside the normal save transaction. The open tab can retain the prior version. Patch only the pin under the same owner and version guards and acknowledge it to a matching tab without replacing a pending draft.

**Review.** The [merge helper](../src/features/editor/conflict-merge.ts#L23) reduces each side to one changed span. Local first and last line edits enclose an independent middle-line disk edit, so the current helper declines. World entries, renamed chapters and linked text are intentionally excluded. First require a verified ancestor or withhold merge. Then use bounded line edits with explicit choices for overlapping changes, repeated text and insertion ties. Preserve original newline bytes, Unicode and unresolved links. For world entries, compare notes, metadata and fact records separately. A notes-only save should preserve unchanged sidecars byte for byte. Recheck source quotations, provenance and the full entry version at acceptance. Leave the merged result dirty for review.

## 3. Backup retention and storage

**Observed.** The [destination check](../src-tauri/src/services/project_store/backup.rs#L86) rejects overlap with the source. Creating a second copy inside another backup succeeded. Restoring the original then failed because [verification](../src-tauri/src/services/project_store/backup.rs#L344) rejects additional children. Reject targets inside existing backup folders, including their payloads, before creating anything. Apply the same check to restore destinations. Verify that both the original inventory and restoration still work after a refused attempt.

**Observed.** Setting the disposable schedule's last success one hour ahead of the clock caused an immediate second copy. Replacing the most recent folder with a directory containing only an invalid seal file still allowed a due copy. The [schedule](../src-tauri/src/services/project_store/backup/schedule.rs#L57) checks the file's presence. It does not establish the health of a prior backup. Treat backward time separately from elapsed days and verify the intended destination before writing.

**Review.** Every scheduled copy is a full folder, including saved revisions and recoverable deleted work. The project write lock spans the inventory, copy and verification. One local run copied 2,207 files with 805,933 payload bytes in 2.42 s and restored them in 2.66 s. This excludes filesystem allocation overhead. The [copy receipt](../src-tauri/src/services/project_store/backup.rs#L375) contains logical bytes but the dialog shows only the file count. A successful publication followed by a failed schedule write can leave a valid copy unrecorded and due again.

**Do not prune by name, age, matching UUID or seal alone.** Manual and daily copies share an envelope. A restored clone retains its UUID. The schedule stores only the latest folder and loses that pointer on disable. There is no reliable catalog of older schedule-owned copies.

1. Keep all copies by default. Show measured usage, last verified success, available space when known and a preview of recoverable space. Report unavailable drives and low space without deleting a backup to make room.
2. Give each new schedule a durable identity. Keep local receipts for canonical source, destination, exact child, inventory digest and publication state. Reconcile interrupted publication before repeating it. Keep receipts outside the verified backup folder.
3. Offer reviewed cleanup only for positively identified daily copies. Protect manual, legacy, changed, unrelated, incomplete and currently restoring copies. Require a verified survivor and a user-selected minimum. Serialize cleanup with restore and creation, recheck identity after preview and refuse unexpected files or redirected paths. Test same-UUID clones, drive replacement, concurrent windows, interrupted writes and failed cleanup. Never sweep temporary folders by prefix.

## 4. Semantic retrieval and evidence freshness

**Observed correctness gap.** With one accepted cargo fact valid in years 3–10, scene year 5 returned the quoted value. Adding a different accepted value for the same predicate and interval reduced scene matches for the original value to zero. Validating the original quotation and its metadata still returned `current` and `dependencies_current=true`. The words had not moved, but the fact was now disputed. The experiment used the fact dependencies directly, without sending a model request.

[Response dependencies](../src-tauri/src/services/ai_harness/disclosure.rs#L291) describe quoted fields, their metadata and applicable parents. [Validation](../src-tauri/src/services/search/memory.rs#L541) collects under the default research policy. [Authority and scene eligibility](../src-tauri/src/services/world_store/fact_policy.rs#L106) also depend on sibling assertions, viewpoints and linked causes. Preserve navigation to a current quote while requiring fresh review when its interpretation changes. Re-evaluate the original cutoff, viewpoint, allowed owners and effective authority per evidence group. Test new disputes, removed characters and deprecated causes without revealing unrelated facts.

**Observed cost.** A temporary project used the existing [performance fixture](../src-tauri/tests/support/performance_helpers.rs#L26) with 100 chapters and 1,000 world entries. A debug native run queried “ordinary manuscript prose” with the installed English encoder. Both modes returned 2,396 hits, 20 per page, with no reported source failures.

| Request | Elapsed time |
| --- | ---: |
| First literal lookup | 270 ms |
| Repeated literal lookup, 5,500 field projections reused | 235 ms |
| First meaning lookup including weight loading | 660 ms |
| Repeated meaning lookup, page 1 | 319 and 340 ms |
| Meaning lookup, page 2 | 337 and 330 ms |

[Meaning search](../src-tauri/src/services/search/memory.rs#L439) collects the sources and [encodes eligible passages](../src-tauri/src/services/search/retrieval/related.rs#L66) on each request, sorting before pagination. [AI preview](../src-tauri/src/services/ai_harness/memory_scope.rs#L599) and [authorization](../src-tauri/src/services/ai_harness/disclosure.rs#L629) also rank separately. The counters describe the literal cache. Code inspection established that passage vectors are recomputed. The repeated timings alone cannot isolate encoding cost.

- Preserve saved-versus-draft provenance before converting to ranked sources. Start with bounded in-memory reuse. If persisted, use only a disposable local index with clear and rebuild controls. Key saved vectors by project and root, complete owner, field, exact passage digest, segmentation, model and tokenizer revisions. Keep questions, selections, private drafts, empty overlays and history out of persistent storage. Refresh scope, coordinates, validity and conflicts on every use.
- Count encoder calls. Unchanged second pages should encode no saved passages. A one-passage change should invalidate only affected ranges, including neighboring context. Compare rankings and exact Unicode anchors against a fresh scan after undo, same-size external replacement, project switch and cache corruption. Bound unpunctuated text, result sizes and cancellation latency. Keep a working fallback when SQLite is unavailable.
- **Review risk.** [Dispatch](../src-tauri/src/cmd/ai_operation.rs#L58) revalidates after consuming a preview and before registering the operation. [Window cancellation](../src-tauri/src/services/ai_harness/operations.rs#L148) covers registered runs. Pause between consume and register, close the window, then resume. Require zero sends. No live provider was used and this race was not reproduced.

## 5. Project opening and large chapters

**Observed.** Holding the second tab read unresolved kept the whole workspace hidden after the active read completed. [Session reads](../src/features/editor/session-reads.ts#L7) prioritize the active tab, but [project loading](../src/App.tsx#L328) awaits all of them. On the same 100-chapter fixture, median native times across three runs were 27.7 ms for the workspace summary, 32.7 ms to read the active chapter through a second workspace scan and 0.27 ms to read the same unlinked chapter directly. These are service times, not total desktop startup.

**Observed.** With one versus four reachable projects of this size, median recent-list refresh rose from 27.7 to 111.9 ms. Remembering the selected project rose from 60.3 to 125.4 ms. Each figure uses three runs on recently written files.

**Review.** [Recent project statistics](../src-tauri/src/services/project_store/recent_projects.rs#L39) read whole workspaces. Remembering the target first computes its own stats, then refreshes the list. With 12 reachable recents including the target and no initialized session, the normal path can do 15 workspace reads before switching, including summary and [active lookup](../src-tauri/src/services/project_store/project_lifecycle.rs#L207). This is a call count derived from code. With saved tabs, each [world-entry read](../src-tauri/src/services/world_store/edit_world_entries.rs#L58) attaches another workspace. Linked chapters can reread all world entries.

Cache optional recent statistics and refresh them off the opening path. Reuse one inventory per open. Read and validate the active body first, then hydrate remaining tabs in bounded groups. Preserve the saved order, retry unavailable tabs, reject late responses after switching and avoid overwriting the saved session with a partial list. Measure Home click to first accepted keystroke separately from completion of all 80 tabs. Include missing and slow drives.

### Editing measurements

Production Chromium with an offline desktop bridge measured keydown to the second animation frame. Each row reports the median of three runs' p50 and p95 values and the single highest sample. The [standard benchmark](../tests/e2e/story-memory.spec.ts#L489) uses 100 measured keys per run. The extra cases used 30, all at the end of a 200,000-word CRLF chapter after five warm-ups. The dense case added one alias matching “brown dog” in all 20,000 repeated sentences.

| Chapter and edit position | World entries | Median p50 | Median p95 | Max |
| --- | ---: | ---: | ---: | ---: |
| 200k, LF start, curly apostrophe | 1 | 16.3 ms | 18.6 ms | 30.6 ms |
| 200k, CRLF end | 1 | 26.5 ms | 31.4 ms | 35.9 ms |
| 200k, CRLF end | 500 | 67.0 ms | 483.2 ms | 510.8 ms |
| 200k, CRLF end, dense alias | 500 | 90.4 ms | 486.1 ms | 507.7 ms |

The 500-entry case without hits had per-run p95 values of 88.1, 494.7 and 483.2 ms. The spikes warrant profiling. A short sample makes p95 sensitive to a few stalls. Neither the alias matcher nor the line-ending conversion alone is established as the cause. The standard 50k LF case with 500 entries had a median p95 of 13.2 ms.

[Editor serialization and offset conversion](../src/shared/components/ManuscriptEditor.tsx#L180), [whole-text alias scans](../src/features/context/inline-entity-links.store.ts#L86), [decoration rebuilding](../src/features/context/inline-entity-links.extension.ts#L34) and [Markdown fence scanning](../src/features/editor/formatted-markdown-editing.extension.ts#L103) are candidates for instrumentation. Compare equal-length LF and CRLF cases at both ends. Trace main-thread stalls, layout, collection, checkpoint timing and resolver calls before optimizing. Preserve original separators, exact offsets, undo, ambiguous links and scene boundaries. Include cursor-only movement, scrolling, paste and long fenced blocks.

## Verification and limits

- The existing suites passed 110 focused frontend tests, 88 Rust library tests, 13 integration tests for recovery and disclosure, and 36 performance-suite tests. Three optional library probes were skipped. The 15 standard editor benchmark runs completed.
- Temporary audit probes used the real React callbacks, a keyboard walkthrough, nine additional browser measurements and isolated native fixtures. They recorded current behavior, including failures outside existing assertions. No author files, real recent list, production backup schedules or live chat service were used. The local embedding model ran on synthetic text only.
- The audit left application code unchanged. Convert the observed failures into permanent regression tests before changing behavior. Real drive removal, hard process termination, multiple desktop windows and other operating systems remain integration checks.

## Batch 3 implementation and verification

| Phase | What changed | Boundary that remains |
| --- | --- | --- |
| 3A | Save All captures each submitted generation, checkpoints before publication and reports results per tab. A device-local receipt survives interruption. Retries can target one tab. Manuscript and world writes check the selected UUID, resolved root and disk version. | Separate files and separate tabs cannot all be committed at once. An interrupted acknowledgement can leave a write unconfirmed. Open the tab and check before retrying. An external program can still race the last check and file replacement. |
| 3B | New checkpoints retain a common ancestor. Independent changes combine in a draft. Overlaps require decisions. Reload and merge recheck the reviewed owner. Note and pin saves preserve unrelated metadata and facts. | Linked or renamed chapters and unverified ancestors need manual review. Each comparison is bounded to 50,000 lines and 8 million UTF-16 units per version and 64 unresolved regions. |
| 3C | Copy and restore reject nested backup targets. Device receipts bind daily copies to a schedule and a physical location. The storage preview and move revalidate the eligible set. | Keep all is the default. A move preserves each backup on the same drive. Only the writer can decide whether to delete it later. Disk space estimates exclude allocation overhead. |
| 3D | Meaning search reuses up to 16,384 saved passage vectors in memory. Evidence checks repeat scene and authority decisions. Closing a window cancels pending preparation and authorization. | Eligible sources are still read and scored. Older dependencies without a recorded scene use research mode. Closing a window cannot recall data a provider has already received. |
| 3E | Home refreshes the latest counts in the background. The selected tab opens first. Four readers fill the other positions. The editor reuses unchanged line matches, indexes CRLF offsets and limits decorations to visible ranges. | Linked or multiline matches can still need a full scan. The workspace summary still reads the project inventory. |

### Native opening measurements

Three runs on Windows with 100 chapters and 1,000 entries per synthetic project produced these medians. Each stage was timed separately in a debug build. The Home list now refreshes counts for the latest project and reads cached counts for the rest. The selection path defers that work.

| Stage | One project | Four projects |
| --- | ---: | ---: |
| Home list | 3.36 ms | 3.48 ms |
| Remember selection | 1.74 ms | 2.56 ms |
| Workspace summary | 28.64 ms | 28.68 ms |
| Active unlinked chapter | 0.71 ms | 0.37 ms |

Reproduce with `cargo test --locked --manifest-path src-tauri/Cargo.toml --test project_tests measure_open_stages_with_recents -- --ignored --nocapture`. Fixture creation is outside the timed sections. The original four-project list and selection medians were 111.9 and 125.4 ms.

### First input and typing measurements

The final production Chromium run used one worker after the other suites finished. All 36 benchmark cases passed. In the offline Home test the first keystroke appeared at a median of **99 ms** after the click. At that time the bridge was still holding 79 reads. The test then released them and observed all 80 tabs at a median of **139 ms** from the click. Both timings include browser automation and omit native disk latency.

The following are medians of three p50 and p95 values and the highest individual keydown-to-second-frame interval. The test uses five warm-ups and 30 timed keys per additional end-position case. The original start-position case uses 100 timed keys.

| 200,000 words, curly punctuation | World entries | Median p50 | Median p95 | Maximum |
| --- | ---: | ---: | ---: | ---: |
| LF start | 1 | 16.7 ms | 18.9 ms | 513.9 ms |
| CRLF end | 1 | 22.7 ms | 26.0 ms | 31.9 ms |
| CRLF end | 500 | 24.3 ms | 27.2 ms | 34.1 ms |
| CRLF end with dense alias | 500 | 25.6 ms | 35.7 ms | 514.5 ms |

In the two samples above 500 ms the first animation frame arrived after 14.9 and 23.1 ms respectively. Chromium reported no overlapping main-thread long task for either sample. The gap arose between frame callbacks. This does not establish the cause or rule out occasional visible stalls on a desktop. The benchmark retains the slow samples and reports both timings.

### Verification scope

The Windows release gate passed, including 616 non-stress native checks and the offline harness suite. The final frontend run passed 577 tests and the production build. The backend performance selection passed 36 tests. Both installed semantic encoder probes passed against synthetic material. The browser smoke suite passed 40 desktop and compact checks. The 24 performance-only entries skipped in smoke run separately in the production configuration. The suites overlap.

All checks used disposable fixtures or an offline bridge. Real drive removal, termination during an operating-system file replacement, other operating systems and live generation with Gemma were outside this run.
