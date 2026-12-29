# Batch 4 functional audit

Reviewed StoryWriter at `2687cc1` on Windows. The original findings below describe that revision. See the [implementation follow-up](#implementation-follow-up) for the subsequent changes and measured results.

## Decision

**Start with what authors share, what they authorize and what the app writes.** The highest-risk cases occur when a preview and the resulting action disagree. The next risk is attaching the right words to the wrong character or scene. Broadening the workflows before addressing those failures would make verification harder.

| Suggested order | Work across the five phases | Release condition |
| --- | --- | --- |
| 1 | **Publication and AI disclosure** (4D, 4A) | A private marker cannot appear in a suggested public filename or reading copy. An author can see exactly which surrounding text will accompany a selection. |
| 2 | **Project, undo, revision and import identity** (4B, 4C, 4D) | Undo cannot expose another project’s text. A stale decision cannot alter a replacement project or substitute different historical bytes. A partial import cannot default to duplicating completed sections. |
| 3 | **Link and scene ownership** (4B, 4C, 4E) | Deleting one occurrence cannot transfer its character or plan to an unrelated survivor. Uncertain matches remain visible for repair and supply no scene defaults. |
| 4 | **Editing and exchange fidelity** (4B, 4C, 4D) | A reviewed restore can handle legitimate additions and deletions. Edits preserve unrelated separators, metadata and text. Import and publishing account for each omission. |
| 5 | **Retrieval and editor cost** (4E) | An unchanged next page avoids a full re-encode just above capacity. Explicit links and multiline aliases have measured, bounded editing costs. |

Here **P0** means a blocker for recommending the affected workflow. **P1** means a reproducible correctness or reliability issue worth fixing before expanding that workflow. **P2** covers friction, scale or a product choice. A native command reproduction proves what that command accepts. Where the normal UI uses another path, that distinction is explicit.

**Until fixes land**, inspect the output filename as well as the file contents before sharing. Keep private paths and notes out of material selected for publication. For a sensitive rewrite, isolate the passage from later scenes before submitting it. After an interrupted import, verify each proposed item against what already exists. Keep a separate copy before reorganizing chapters with repeated names or unusual scene separators.

## 4A · Scene-aware story intelligence

### P0 · The rewrite preview omits neighboring text that reaches the model request

A synthetic chapter contained `Needle begins here.`, a scene break and `In the future, ADJACENT_SECRET.` The first scene was year 5 with one viewpoint, the second year 25 with another. The selected range was only `Needle`. With a scene cutoff of 5 and the active document as the only source, the preview showed the active target, no evidence rows and no blocker. The final JSON assembled for the provider contained the later marker alongside the earlier cutoff. An offline provider double captured the request before transport. No model received it.

The [selection helper](../src-tauri/src/services/ai_harness/memory_scope.rs#L282) includes up to 2,048 UTF-8 bytes on each side. It respects character boundaries but does not inspect scene boundaries. [Preview construction](../src-tauri/src/services/ai_harness/disclosure.rs#L576) and [request rendering](../src-tauri/src/services/ai_harness/selection_edit.rs#L291) expose different levels of detail. A separate mounted review dialog with the captured response shape showed [general mixed-chapter and prose warnings](../src/features/ai/context-selection-transparency.tsx#L414) and enabled approval. Those warnings do not identify the text actually included. Limiting additional evidence to facts also leaves the active chapter available.

**Fix and gate.** Build the visible excerpt and the request from one approved set of spans. Default scene-aware selections to the selected scene. Offer an explicit expansion with a fresh preview. For uncertain boundaries and cross-scene selections, ask the writer to choose the scope. Compare exact preview bytes with an offline captured request for rewrite, chat and follow-up operations. Include emoji, CRLF, unsaved edits, zero additional sources and a cutoff that changes after preview.

### P1 · A fact filter cannot protect the same information in prose

A fact learned in year 20 was excluded at year 5. The same information in free-form notes remained searchable and reached a reviewed request. A future chapter passage also remained available with an unverified-evidence warning. The narrower facts-only choice excluded the extra note. Previous chat history and private scene-plan notes also stayed out of the captured requests. These are [documented scope limits](author-workflows.md#review-with-a-scene-date). A current, unrestricted fact valid from year 1 to 2038 also disclosed its future end date in the rationale at year 5. An expiry can itself reveal a plot event.

Offer a stricter scene-aware choice that excludes known future prose, treats undated material as uncertain and omits future-only rationale details. Keep broader author research available. An unrestricted fact is not proof that the viewpoint character knows it. Preserve that distinction in search, preview and generated evidence descriptions. Test the same secret independently in a fact, note, neighboring scene, pinned chapter and expiry date. A required pin that conflicts with the chosen scope must require resolution.

### P2 · Supporting scene metadata needs a freshness rule

Retiming a supporting passage from year 4/viewpoint A to 25/B left an earlier approval usable. Changing it again to 35/A left both the quote and dependencies current. The [target chapter binds scene structure](../src-tauri/src/services/ai_harness/memory_scope.rs#L469). Supporting prose currently has no equivalent scene eligibility guarantee. This is a design gap for stricter filtering. The quotation itself had not changed.

Bind any scene, date, viewpoint and authority decisions actually used for a supporting excerpt. Recheck on send and before applying a response. If the quote is unchanged, navigation can remain available while an edit requires review. Keep whole-year dates until order within the same year has a defined meaning for existing records, calendars and unknown dates.

## 4B · Recovery, link integrity and revision history

### P0 · A reviewed version can belong to the wrong owner or snapshot

- Replacing only the manifest UUID while keeping the same chapter bytes allowed a checked [chapter rename](../src-tauri/src/services/document_store/chapter_organization.rs#L41). The registered [restore command](../src-tauri/src/cmd/revisions.rs#L56) also accepted this replacement for a direct chapter restore. The standard chapter UI instead [stages a diff](../src/features/revisions/revision-history.tsx#L166) and saves it through the guarded editor. That direct command result is not evidence that the normal chapter UI bypasses its guard.
- After previewing an older world revision with no integrity value, changing the historical snapshot and restoring it wrote the replacement. The [world UI](../src/features/revisions/revision-history.tsx#L185) submits the revision ID and current entry preconditions. Those checks do not attest to the bytes shown in the preview. Verified history already rejects a damaged integrity-protected snapshot.

**Fix and gate.** Require the opened project ID and canonical root before journal recovery on every affected action. Bind both the current owner version and the reviewed historical content, including companion files and explicitly absent files. Recheck under the writer lock. Preserve access to readable legacy history with an explicit fresh review. Reject stale applications without modifying project files, revision records, pending journals or drafts. Apply the same test matrix to scene changes in 4C.

### P0 · Undo can cross a document lifetime

The mounted editor recovered earlier private text through Undo when a second project used the same path, document key and visible text within the same running app. A same-text reload also recovered undo depth 1 and made a clean tab appear dirty. The [workspace supplies a path](../src/app/StoryWriterUI.tsx#L5602). The [in-memory history cache](../src/shared/components/editor-state-cache.ts#L48) matches a document key and normalized text. Remounting on a reload epoch does not partition that cache. This was a component reproduction using the shell’s key shape, not a process restart.

Use a dedicated history identity with project UUID, canonical root, tab identity and an invalidation generation. Keep normal tab switching intact. Explicit reload, merge, a different project and a fresh document lifetime must not resurrect prior sessions. Do not change the project path passed to unrelated commands that currently share the same variable.

### P1 · Link verification can silently change character identity

In `Captain Nara went east. General Nara went west.`, each Nara had a different saved owner. After deleting the second sentence, the native save persisted both links as **verified** at the same UTF-16 range `[8,12)`. Reopening returned both. A second fixture with two occurrences of Ari retained the wrong association even after restoring the original prose. The mounted editor could also produce two clickable marks for the one survivor.

The [quote relocation helper](../src-tauri/src/models/story_memory.rs#L134) accepts a single remaining match. [Native resolution](../src-tauri/src/services/context/inline_entity_links.rs#L63) and [editor resolution](../src/features/context/inline-entity-links.store.ts#L92) evaluate each original link independently. A link suitable for a navigation guess can become a persisted identity. Ordinary saves and scene moves also dropped unrecognized nested link fields.

**Fix and gate.** Reconcile the whole set of links together. Previously distinct occurrences must not silently converge. Retain original evidence for unresolved choices. Preserve unknown fields while patching only known link data. Test deletion, undo, reversal, a save followed by reopen, identical neighborhoods, and the raw-versus-editor coordinates in 4E. Compare the clickable target, context panel, AI source and on-disk entry ID.

### P1 · A link can commit and still report failure

After reading a valid chapter, a synthetic unrelated story descriptor was damaged. The real bind command returned a JSON parsing error. The link was already on disk and retrying the prior version conflicted. The [update helper](../src-tauri/src/services/context/inline_entity_links.rs#L252) commits before rebuilding the entire workspace. Return an acknowledgement for the committed owner and version independently of refresh warnings. Verify that a malformed sibling cannot create an apparent failure after publication or a duplicate on retry.

### P1 · Recovery and revision review can misclassify legitimate edits

| Observed behavior | Cause and acceptance check |
| --- | --- |
| A title-only draft from v1 was restored over v2. Reverting the title marked the tab clean while it still displayed v1 prose. | [Draft adoption](../src/App.tsx#L543) and [dirty comparison](../src/features/editor/multiple-document-tabs.store.ts#L107) need distinct merge-ancestor and current-disk baselines. A clean state can [retire a written checkpoint](../src/features/editor/use-draft-protection.tsx#L244). The probe established the false clean state, not loss after a crash. Test close, undo, autosave and restart while the displayed body differs from disk. |
| Six valid historical changes failed to stage, including insertion into nonempty text, deletion, whitespace, a particular emoji substitution, blank output and LF-to-CRLF. An ordinary replacement worked. | The [revision diff](../src/features/revisions/revision-history.store.ts#L130) passes through [AI replacement validation](../src/features/ai/selection-ai-actions.store.ts#L200). Use an exact revision-specific splice that permits empty sides, respects Unicode boundaries and rejects a changed current buffer. Keep the AI validation rules intact. |
| Deleting and undoing the lone LF in `A\r\nB\nC\r\n` yielded `A\r\nB\r\nC\r\n`. | [Source reconstruction](../src/shared/components/ManuscriptEditor.tsx#L383) uses the first separator for a recreated break. Preserve removed separators in history. Compare exact bytes after undo, save, switching tabs and reopening. |

Retain the [current merge exclusions](../src/features/editor/conflict-merge.ts#L134) for renamed or linked chapters, unverified ancestors and excessively large comparisons until ownership and baseline checks pass. Historical manuscript restore currently preserves the current title. Restoring titles should be an explicit choice once their historical provenance is available. Increasing the closed-tab cache size would not fix undo isolation.

## 4C · Scene organization and plan ownership

### P0 · A scene approval can affect the wrong folder

A backup was restored to a separate folder and opened. A native scene preview token from the source applied to that copy, changing the copy alone. This reproduced by submitting the old token with the new path. It does not show the UI spontaneously switching paths. In a second test a stale request for another UUID completed that folder’s pending journal **before** rejecting the request. The [review service](../src-tauri/src/services/document_store/scene_history.rs#L177) starts a transaction before validating the requested identity. A restored copy can have the same UUID and chapter bytes.

Include both the opened location and UUID in every preview, application and reversal. Check both before journal recovery and at publication using the [existing bound transaction](../src-tauri/src/services/project_store/atomic_write.rs#L233). Test two open copies, identical chapter IDs and a foreign pending journal. Reject without changing either root.

### P1 · The outline, plans and author text can diverge

| Reproduction | Fix and regression gate |
| --- | --- |
| After publishing only the body of a two-file journal, the outline returned `Chapter 1 / New text`. The editor reconciled to `New title / New text`. | Use the same consistent read boundary for [outline batches](../src-tauri/src/services/document_store/scenes.rs#L72), defaults, previews and history. Pause at every replacement boundary and compare owner versions. |
| A short scene quoted inside unrelated prose inherited a plan. Deleting one of two identical passages also let the survivor inherit the sole plan. Each supplied year 1420 to scene defaults. A generic shared `Chapter: ` prefix could preserve a plan across an unrelated replacement. | [Scene reconciliation](../src-tauri/src/services/document_store/scene_records.rs#L95) needs original occurrence counts and independent surrounding evidence. Withhold [date and viewpoint defaults](../src/features/editor/scene-defaults.ts#L22) on ambiguity. Test quotations, deletion, generic headings, unique relocation and explicit reassignment. Two competing planned duplicates already stayed unresolved in the control. |
| Moving Alpha out of `Alpha\n***\nBravo\n###\nCharlie` changed the separator between Bravo and Charlie to `***`. Splitting an earlier passage also changed untouched gaps. | Edit the [actual affected boundaries](../src-tauri/src/services/document_store/scene_edits.rs#L78). Compare all surviving adjacencies byte for byte through preview, apply, undo and reopen, including blank lines, mixed separators and nested link fields. |
| A foreign-project world entry was accepted as the viewpoint and twice as a participant. Two copied scene IDs across chapters went undetected until a combined edit. | Verify [plan references](../src-tauri/src/services/document_store/scene_records.rs#L214) for uniqueness and project ownership. Surface duplicate scene IDs before review. Retain missing legacy references for explicit repair and give independent copies fresh identities. |

**P2 · History and movement.** After an outside reorder, the outline showed a plan at index 1 while the preview’s earlier state showed index 0. After merging two passages, the second plan remained in immutable history but was absent from the summary. A later punctuation edit blocked reversal. Project both sides against their own text and offer read-only [group inspection](../src-tauri/src/services/document_store/scene_history.rs#L104) with explicit recovery as an unassigned plan. Preserve the checks on full reversal.

The [organizer](../src/features/editor/scene-organizer.tsx#L77) intentionally limits movement to one story. Defer cross-story moves until both sides use fully qualified owners in the UI, token, journal, references, history and undo. Use two stories that each contain `chapter-1`. Test dirty tabs, moved quotations, interruption, reversal from either story and copying without shared IDs.

## 4D · Import, publication and sharing

### P0 · Private material can survive publication

Publication probes inspected the emitted files, including extracted PDF text and DOCX/EPUB members. No files were shared externally.

| Input and observed output | Release check |
| --- | --- |
| The real compile dialog suggested `Harbor -!--PRIVATECAST---.md` from `Harbor <!--PRIVATECAST-->`. A Markdown link in the title similarly put path segments in the name. The native publisher accepted both. The visible title in the body was clean. | Build [suggested names](../src/features/import-export/compile-manuscript.tsx#L43) from the reviewed public title or a neutral fallback. Test every extension, comments, link destinations and reserved names. Preserve explicit author naming. |
| A Windows network path retained share and directory names. The network-path-only EPUB gave no warning. A path containing `Adele Smith` became `[local file omitted] Smith\HIDDENSPACE\book.txt` despite a removal warning. Markers survived in TXT, Markdown, DOCX, EPUB and PDF. | Detect [local references](../src-tauri/src/services/import_export/prose.rs#L10) before Markdown tokenization, including quoted, network and space-containing paths and file URIs. Require review of ambiguous boundaries. Check rendered text, filenames and archived content. Include ordinary prose and valid public links as negative controls. |
| An HTML comment before an opening metadata block exposed a private field in all five outputs. Conversely, `At 8:30, they met at the park.` between opening dividers vanished as metadata. | Share an [opening-header recognizer](../src-tauri/src/services/import_export/prose.rs#L164) with [scene parsing](../src-tauri/src/services/document_store/scene_boundaries.rs#L59). Handle BOMs, leading comments and mixed line endings. Distinguish a clock time from a metadata key. Surface ambiguous cases before publication. |
| A reference-style link `[map][SECRETREF]` whose definition was in a later scene emitted the private key in all five formats. The destination itself stayed hidden. | Resolve definitions across the chapter before projecting selected scenes. Test either scene included or omitted. Keep only the public label and warn about genuinely unresolved references. |

### P1 · Import can disclose hidden text or offer duplicate chapters

- **Hidden Word text.** A DOCX fixture contained directly hidden text and a run hidden by a character style. The latter entered the manuscript despite the notice “Hidden runs are omitted.” The [reader](../src-tauri/src/services/import_export/office/read.rs#L403) needs bounded style inheritance and explicit overrides, or a clear review state when visibility is uncertain. Check paragraph, character, inherited and table styles. An ordinary paragraph beginning `# literal hash` also became a heading and disappeared from the body. Retain Word heading provenance through conversion.
- **Partial retry.** In a 17-section import, a controlled chapter-position failure occurred after the first 16 committed. Retrying unchanged selected only the last section. Editing just that section made **all 17 default-selected**. The [receipt](../src-tauri/src/services/import_export/intake/discovery.rs#L373) includes the entire file digest and ordinal. Duplicates still require confirming the import. Keep whole-file review freshness separate from matching completed sections. Distinguish already imported, changed, new and ambiguous items. Require an explicit choice for uncertain copies. Test inserted headings, identical sections and previously imported chapters edited by the author.
- **Omitted sections.** A 16,385-byte middle title in a three-section source left only the first section available. The file-level error did not account for the third. [Validate per section](../src-tauri/src/services/import_export/intake/discovery.rs#L321) or reject the entire file clearly. Every source section must have a disposition, including when the review budget is exhausted.

### P1 · Reading-copy fidelity

A nested list fused `alpha` and `beta` into `alphabeta` in Markdown, DOCX and EPUB. Reparsing generated Markdown converted an escaped numbered paragraph to a list, lost a hard break and decoded literal inline-code `&copy;` as ©. Preserve [list and block boundaries](../src-tauri/src/services/import_export/prose.rs#L114) and [escape written Markdown in context](../src-tauri/src/services/import_export/prose.rs#L261). Compare visible text and style spans after reparsing. Flattening unsupported formatting should never join formerly separate words.

### P2 · Remaining exchange and display limits

- [Mixed editable packages](../src-tauri/src/services/import_export/intake/discovery.rs#L256) reported partial success for each separate mode even with all members present. A missing unselected world file blocked a valid chapter. Validate all manifest paths safely and distinguish excluded members from unavailable selected members. Verify both modes and retry after repair.
- An item 22 bytes over 16 MiB [exported intact with a warning](../src-tauri/src/services/import_export/editable/parts.rs#L29). Package review and loose-file heading split both returned no selectable rows. Offer ordered chunks with explicit integrity and reassembly rules. Test the exact limit, one byte above it, multibyte text, CRLF, cancellation and a missing part.
- DOCX and EPUB placed the first subheading at the chapter’s level. Strikethrough appeared as literal markup and inline code styling was lost. Current proofs are text-only. Preserve semantic hierarchy and disclose unsupported styles. [PDF](../src-tauri/src/services/import_export/pdf.rs#L25) refused the tested Chinese, Hebrew and Arabic examples safely. Russian and accented Latin rendered. [DOCX](../src-tauri/src/services/import_export/office/word.rs#L69) and [EPUB](../src-tauri/src/services/import_export/office/ebook.rs#L34) retained Hebrew and Arabic characters without explicit direction settings. Validate reading order in independent readers before claiming support.

**Controls.** Ordinary inline link and image targets were removed. PDF, TXT and Markdown previews matched the published bytes in the controls. Editable manuscript and note bodies preserved Unicode, indentation and CRLF. A same-length source change after review was rejected without creating an import receipt or chapter. Exact preview-to-file equality does not prove the transformation from the manuscript was correct.

## 4E · Retrieval and editor performance

### P1 · One extra saved passage can eliminate all reuse on the next page

The [cache](../src-tauri/src/services/search/retrieval/vectors.rs#L10) holds 16,384 vectors in first-in, first-out order. Each page [visits eligible sources again](../src-tauri/src/services/search/memory.rs#L450). With a fixed scan order, the first miss in an over-capacity collection can evict exactly the vector the next sentence needs. The effect depends on order and prior cache contents.

**Probe.** Use a fresh native process for each size, an otherwise empty project, one chapter and a story filter. Repeat `The blue car passed the river at station {i}.` on individual lines with distinct numbers starting at zero. Search for `blue car at the river` with the installed offline encoder. Request 20 results per page in order 1, 2, 1, 2, 3. One title also enters the cache. Verify the source range and quotation for every returned hit. The times below are medians of the four requests after the first. The counts are saved-passage counters per repeated request, excluding the query.

| Sentences | Saved passages including title | Reused | Re-encoded | Median subsequent page |
| ---: | ---: | ---: | ---: | ---: |
| 8,000 | 8,001 | 8,001 | 0 | 57 ms |
| 16,383 | 16,384 | 16,384 | 0 | 120 ms |
| 16,384 | 16,385 | 0 | 16,385 | 556.5 ms |
| 20,000 | 20,001 | 0 | 20,001 | 691 ms |

All requested pages returned 20 hits with correct spans. In a separate growing-corpus run, the first page above capacity still reused most entries. On later pages it lost about half the hits. A single warm lookup would miss the cold-start ordering problem.

**Open tabs.** The [shell](../src/app/StoryWriterUI.tsx#L6026) submits even clean open tabs as overlays. The [search service](../src-tauri/src/services/search/memory.rs#L474) correctly bypasses saved caching for those. The same 8,000 sentences supplied unchanged as a loaded document took a median 231 ms on repeated pages. Both saved-vector counters reported zero. Those counters do not measure encoder calls on private overlays.

**Fix and gate.** Start with a scan-resistant admission strategy or bounded, short-lived reuse of ranked saved-source results. Do not solve the problem solely by raising the limit. Continue checking current permissions, source versions, quote coordinates, scene policy, cancellation and open overlays on every request. Keep private drafts, empty overlays, queries and selections out of persisted indexes. Test just below, exactly at and just above capacity, forward and backward paging, a single changed passage, undo, identical clean tabs, same-size external edits and project switching. Compare every returned owner and UTF-16 range with a fresh scan. Measure saved hits, saved misses and uncached calls separately.

### P1 · The editor and context panel disagree on the same link

A mounted editor displayed two independent clickable owners for a verified `Night\r\nWatch` while the context resolver selected the one author-bound entry. A repeated name whose unique neighborhood crossed CRLF lost its clickable binding. The [editor extension](../src/features/context/inline-entity-links.extension.ts#L98) searches normalized text while the [context panel](../src/features/context/context-panel-redesign.store.ts#L142) uses the original text. Resolve on the original source once and [convert the resulting positions](../src/features/editor/scene-boundaries.ts#L74) for display. Include lone CR, emoji, mixed newlines, missing entries and pasted multiline aliases in the same link tests as 4B.

With 48 saved links across 800 identical neighborhoods, the frontend emitted **38,400 unresolved rows and zero explicit owners**. Same-version native validation can use the exact saved positions. Give unchanged saved positions priority, look up each distinct quotation once and bound the UI to one row per occurrence. The unchanged fixture should retain all 48 choices and yield at most 800 occurrence rows.

### P2 · A single exception cancels incremental alias matching

Seven warmed end edits in a synthetic 200,000-word CRLF manuscript with 500 entries gave these resolver medians in Node/Vitest. They exclude browser layout, native I/O and autosave.

| Case | No dense matches | 20,000 dense matches |
| --- | ---: | ---: |
| Ordinary aliases | 0.89 ms | 3.16 ms |
| One verified link | 21.30 ms | 35.20 ms |
| One unused multiline alias | 21.11 ms | 35.73 ms |

One verified link with both normalized and raw passes cost 47.69 ms in the ordinary case. The [line-local fast path](../src/features/context/inline-entity-links.store.ts#L80) is disabled for the entire catalog. A single physical line also cost 23.59 ms without matches. Separately, rendering three ambiguity rows from cached matches took 19.43 ms because the [snippet builder](../src/features/context/entity-mention-choices.tsx#L101) expands the full chapter around each hit.

Keep ordinary aliases incremental even when other matches need a different algorithm. Recheck overlapping windows for multiline aliases, index repeated explicit quotations once and slice small Unicode-safe neighborhoods. Extend the production benchmark with these cases and the choices panel open. Compare against matched controls over three runs. The [prior 514 ms frame delays](batch-3-reliability-and-scalability-audit.md#first-input-and-typing-measurements) were not diagnosed by these component timings. Avoid attributing them to the resolver.

## Verification and limits

- The focused existing suites passed **191 frontend tests in 20 files** and **172 native tests** across the Rust library and nine integration targets. The native selection skipped three opt-in probes and filtered one stress case. Passing existing tests alongside the reproductions identifies gaps in those tests.
- Native targets were the library, `ai_disclosure_tests`, `time_aware_world_state_tests`, `inline_entity_links_tests`, `revision_history_tests`, `scene_boundaries`, `scene_structure`, `import_export_tests`, `publishing` and `search_tests`. The frontend selection covered App, context approval, inline links, conflicts, draft review, scene boundaries and plans, story tabs and outline, exchange, revisions, search, world-tab IPC and the manuscript editor.
- Additional disposable probes exercised the behaviors above. Some assertions deliberately expected the current faulty output. They are evidence of reproduction, not permanent regressions or proof of fixes. Convert each case to a failing test for the desired behavior before changing its implementation.
- The AI test used five offline request captures and a separate mounted review dialog with a simulated bridge. The search timings used the installed local English encoder in a debug build. No chat model, external service, author project or actual file sharing was involved. Component checks did not automate a native desktop window. Import interruption was a controlled second-transaction failure. Real process termination, independent Word and ebook readers, and other operating systems were not tested.
- No project format migration, encrypted backups, new model hosting, staged changes or implementation work are part of this audit.

## Implementation follow-up

The revised sequence combines related issues from the original audit. See the [author guide](author-workflows.md) for the new controls and the [format guide](project-format.md) for compatibility details.

| Phase | Implemented behavior | Regression coverage |
| --- | --- | --- |
| 4A | Selection edits default to the enclosing scene and preview the exact surrounding excerpt. Strict scene mode checks supporting prose, dates and viewpoint again on use. Public filenames derive from the reviewed title. Reading copies handle comments, opening metadata, local paths and reference definitions across scenes. | [Offline requests](../src-tauri/tests/command_contracts/scene_scope_contract.rs), [publication files](../src-tauri/tests/publishing.rs) |
| 4B | Reviewed writes check the opened UUID and resolved folder. Revision approval covers the historical snapshot and current entry, including an absent facts file. Reload and recovery separate editing histories. Partial imports compare completed sections independently of whole-file freshness. | [Structural and journal tests](../src-tauri/tests/structural_edit_tests.rs), [editor history](../src/shared/components/manuscript-history.test.tsx), [import retries](../src-tauri/tests/import_export/review-recovery.rs) |
| 4C | Colliding entity choices keep their evidence. Raw source coordinates govern the panel and editor. Uncertain scene plans supply no defaults. Copied IDs can be separated. Historical plans can be recovered as unassigned without reversing subsequent edits. | [Entity choices](../src/features/context/link-integrity.test.tsx), [scene ownership](../src-tauri/tests/scene_structure/ownership.rs) |
| 4D | Exact revision splices support insertions, deletions and newline changes. Structural edits preserve unrelated separators. Import checks Word visibility and heading origin, explains skipped items and verifies editable chunks. Rich reading copies preserve more styling and report conversion limits. | [Splice tests](../src/features/revisions/revision-splice.test.ts), [exchange tests](../src-tauri/tests/import_export/review-recovery.rs), [compilation](../src-tauri/tests/publishing.rs) |
| 4E | A bounded permutation of cache slots replaces ordered eviction. Semantic search rechecks an open chapter against the exact saved title and nonempty body before using saved vectors. Incremental alias matching and short snippets reduce work in the editor. | [Cache](../src-tauri/src/services/search/retrieval/vectors.rs), [paging and source checks](../src-tauri/src/services/search/memory_tests.rs), [production browser cases](../tests/e2e/story-memory.spec.ts) |

### Offline search measurements

The installed local encoder ran the original five-page sequence in a fresh process for each size. Each returned anchor and score was compared with an independently encoded overlay. The clean-tab comparison is one additional request on page three. All times are local debug-build observations.

| Saved passages including title | Original median repeat page | New median repeat page | Vectors reused per repeat | Verified open tab / uncached tab |
| ---: | ---: | ---: | ---: | ---: |
| 8,001 | 57 ms | 53 ms | 8,001 | 57 / 207 ms |
| 16,384 | 120 ms | 120 ms | 16,384 | 126 / 454 ms |
| 16,385 | 557 ms | 109 ms | 16,382–16,384 | 117 / 412 ms |
| 20,001 | 691 ms | 331 ms | 12,075–13,849 | 401 / 538 ms |

To repeat the opt-in measurement, set STORYWRITER_TEST_SEMANTIC_MODEL to 1 and STORYWRITER_PROBE_SENTENCES to the sentence count, excluding the title. Run `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib installed_ordered_semantic_pages -- --ignored --nocapture` separately for each size. Ordinary test runs require no downloaded weights.

### Production editor measurements

All 54 cases in the production benchmark completed. After the final link-repair change, the 27 end-of-chapter cases with 500 catalog entries ran again. The table reports that repeat set at 200,000 words. Each row uses the median of three run-level percentiles, with 30 measured keys per run after warm-up. Times cover keydown through two animation frames in desktop Chromium with the offline bridge. They include browser work, and other validation jobs were active on this computer.

| End-of-chapter workload | Median p50 | Median p95 | Highest sample |
| --- | ---: | ---: | ---: |
| Ordinary, CRLF | 26.1 ms | 43.4 ms | 57 ms |
| Verified link, CRLF | 29.6 ms | 35.4 ms | 481 ms |
| Multiline alias, CRLF | 28.0 ms | 31.4 ms | 486 ms |
| Dense matches, CRLF | 26.6 ms | 36.7 ms | 53 ms |
| Dense with a verified link, CRLF | 33.8 ms | 53.0 ms | 515 ms |
| Dense with a multiline alias, CRLF | 29.7 ms | 49.6 ms | 511 ms |
| Open choices panel, CRLF | 28.3 ms | 33.4 ms | 507 ms |
| One physical line, LF | 52.8 ms | 470.7 ms | 516 ms |

The single-line case remains slow. A temporary trace of this synthetic test showed three Chromium GPU scheduler tasks lasting 502–505 ms. In a separate software-rendering control there were no such long GPU tasks. Its two-frame p95 fell from 500 to 176 ms while the median rose from 81 to 118 ms. These are instrumented observations from one comparison. They do not establish the cause of every delayed frame or predict native WebView performance. Application rendering settings remain unchanged.

### Integrated checks and remaining scope

The release gate passed lint, 619 frontend tests, a production build, 644 native tests and the offline harness (12 runner checks and 339 tests across 36 targets). The separate performance suite passed 36 tests. The smoke run passed 40 checks and skipped the benchmark cases that run separately. These suites overlap. Six native tests were opt-in and one stress test was filtered from the core run. The local encoder probes and the performance suite ran separately.

Live chat generation, native window interaction and independent Word or ebook reader rendering were outside this verification. Cross-story moves, finer chronology and broader multilingual rendering remain deferred. The project format stays at version 1.0.0.
