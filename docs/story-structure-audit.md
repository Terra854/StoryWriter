# Story structure and scene management audit

Reviewed StoryWriter at `6fc24a8` on 2026-12-27 on Windows. This report distinguishes reproduced behavior, risks found by reading the implementation, and proposed decisions. It covers the author workspace, local storage and offline model infrastructure. No manuscript from a real project was used.

## Implementation follow-up

The findings and source line references below describe the baseline commit. See the [author workflow](author-workflows.md#story-outline-and-scenes) for current controls and [project format](project-format.md#scene-plans-and-structural-history) for storage and reversal.

**Desktop workflow.** In a disposable Windows project, a writer could date a flashback, cancel a transfer, review it again with the destination retained, move it to an empty chapter, jump to its prose and use its year in search. After the tab choice persisted, a fresh desktop process opened the destination. Reversing the group restored both Markdown files and both JSON files byte for byte. A forced exit immediately after navigation can reopen the previous tab. The move itself had already been saved. Cross-story moves remain unsupported.

**Drag to review.** On a loaded outline page, drag a saved scene by its grip. The line above or below another scene marks the proposed placement. Drop on a chapter heading to append, or on an empty chapter to place its first scene. **Organize** supports keyboard navigation and destinations on other pages. Both routes check chapter versions, preview the change and require **Apply change**. Escape cancels an active drag. The desktop and compact Chromium tests cover Escape, cancelling the review and applying a reorder through a simulated desktop command bridge. Component tests exercise a forward move, transfer to an empty chapter and a destination that becomes dirty after review.

**Continuity.** A manual check with local Gemma 4 12B through llama.cpp rejected an approval after the scene year changed. A newly approved audit covered both sections of a synthetic contradiction, returned one issue citing both passages in 20.2 seconds and left both source files intact. The private plan title and notes were absent from the preview and result. One trial cannot establish general model accuracy.

**Interaction measurements.** The desktop Chrome method described in section 9 was repeated with two warmups and eleven measured keys per size. Each row represents one active chapter. A component test also verifies that updating a draft with the story outline open does not request another story snapshot.

| Approximate words | Baseline median, ms | Updated median, ms | Updated maximum, ms |
| ---: | ---: | ---: | ---: |
| 10,000 | 14.7 | 11.5 | 25.7 |
| 50,000 | 68.3 | 29.0 | 35.3 |
| 200,000 | 241.1 | 116.9 | 474.4 |

Two additional runs used the debug desktop app with production frontend assets and about 200,000 words spread over many chapters. With 100 chapters the first outline open took 853–865 ms, reopening took 108–111 ms and a keyboard jump to the final passage took 34–92 ms. With 500 chapters the corresponding times were 3,458–3,467 ms, 167–174 ms and 83–136 ms. These samples include WebView automation overhead. A first open still reads the story, and very large single chapters still show typing stalls. Both warrant more profiling.

**Regression checks.** Frontend lint, TypeScript, production build, 474 frontend tests, 28 desktop and compact browser checks, 528 backend core tests, 339 harness tests and 35 performance checks passed. The backend suites overlap. The manual native credential-vault trial was skipped. The build continues to warn about the main bundle size.

## Original audit

### Decision

Build the first release around one author workflow. Open an existing story, navigate every scene, attach a viewpoint or date, move a scene between chapters, then reopen or reverse the move with every passage and link accounted for. This should work offline on a project that has never used a model.

The two prerequisites are **a shared definition of scene boundaries** and **reversible changes across multiple chapters**. The current editor, counter and model sectioner disagree about where scenes begin. The current save journal supports multiple files, but the revision writer cannot record both sides of a move in one transaction. Resolve both before enabling structural edits.

| Priority | Finding | Why it matters |
| --- | --- | --- |
| Block structural writes | [Scene boundaries and identity](#2-scene-detection-identity-and-storage) | A scene selected in one view can cover different text elsewhere. |
| Block structural writes | [Grouped history and draft protection](#8-structural-editing-persistence-and-recovery) | Restoring one chapter after a move could duplicate or remove prose. |
| Block new storage layout | [Project compatibility](#10-test-coverage-and-project-compatibility) | An extra JSON file beside a chapter broke workspace loading in a disposable project. |
| High | [Chapter ordering and ownership](#1-story-and-chapter-architecture) | Restore produced duplicate positions. A bare document selector matched two stories. |
| High | [Navigation and accessibility](#3-outline-navigation-and-manuscript-organization) | Windows line endings displaced the caret. Chapter rows lack keyboard activation. |
| High | [Chronology](#4-timeline-and-chronology) | A relative offset becomes an absolute year in the timeline. |
| High | [World links](#5-characters-locations-and-worldbuilding) and [model context](#6-story-memory-search-and-ai-context) | An edit that changes ownership can invalidate evidence, permissions or review decisions. |
| High for long chapters | [Interaction cost](#9-interface-accessibility-and-large-manuscripts) | A 200,000-word active chapter took about 241 ms per sampled key to reach a second animation frame. |
| Medium | [Progress](#7-writing-statistics-and-progress) | A saved count can differ from the draft even when the text is unchanged. |

“Block” describes a prerequisite for a proposed feature. It does not imply that an existing scene-move command has lost data. There is no such command today.

## 1. Story and chapter architecture

**Current behavior.** A [story](../src-tauri/src/models/story.rs#L18) owns an ordered set of [manuscript documents](../src-tauri/src/models/manuscript_document.rs#L8). Kind and status are strings. There is no part parent, scene collection or outline tree in those types. [Story creation](../src-tauri/src/services/document_store/create_stories.rs#L31) gives every new story a `chapter-1`. [Chapter creation](../src-tauri/src/services/document_store/create_chapters.rs#L53) chooses a free ID in its own story and appends after the highest order. [The workspace reader](../src-tauri/src/services/project_store/project_lifecycle.rs#L105) sorts documents by order across the project. The [sidebar](../src/app/StoryWriterUI.tsx#L1385) filters by story before sorting again. Flattening the raw workspace array would interleave stories.

**Reproduced — restore collision.** In a new story create B after Chapter 1, delete B, create C, then restore B. The returned order was `Chapter 1 = 1, B = 2, C = 2`. [Restore](../src-tauri/src/services/document_store/trash.rs#L539) checks the parent and file locations and returns the original bytes. It does not reserve the old position. Sorting by order alone leaves ties dependent on input order. A content collision and an order collision need separate handling.

**Reproduced — ambiguous export selector.** Create a second story and call [export](../src-tauri/src/services/import_export/project_content.rs#L45) with only `document_ids = ["chapter-1"]`. The service wrote both opening chapters and returned the same item ID twice under different paths. The [current dialog](../src/features/import-export/project-content.tsx#L62) exports whole content categories. This is a service limitation for a future selection workflow, not a demonstrated leak from that dialog.

**Recommendation.** Use project, story and document IDs together for existing owners. Give each authored scene an opaque ID unique within its project, with a separate current owner. Moving preserves identity, copying creates a new ID. Never key by title, line, order or bare chapter ID. Define stable tie handling on read and a reviewed placement when restoring to an occupied position. Keep one narrative order per story. Introduce optional parts only if they can be represented as groups over that order without a second competing order.

## 2. Scene detection, identity and storage

**Reproduced on production functions.** The [toolbar](../src/features/editor/formatted-markdown-editing.commands.ts#L193) inserts `---`. The [formatted editor](../src/features/editor/formatted-markdown-editing.extension.ts#L427) and [client outline](../src/features/editor/outline-navigation.store.ts#L31) recognize runs of three or more hyphens, stars or hashes. [Live counts](../src/App.tsx#L289) and [saved counts](../src-tauri/src/services/project_store/project_lifecycle.rs#L870) count H1/H2 lines. The [model sectioner](../src-tauri/src/services/ai_harness/document_sections.rs#L21) prefers at least two H1–H3 headings, then at least two markers, then paragraph windows. Its markers include literal `***` and lines beginning with “scene ” or “chapter ”. It can merge a leading title and split large sections again to fit a budget.

| Input, with `\n` denoting line feeds | Client outline | Scene count | Rust model sections |
| --- | --- | ---: | --- |
| `One\n\n---\n\nTwo` | One break | 0 | One document |
| `# Title\nOne\n---\nTwo\n## Note\nMore` | Two headings and a break | 2 | Two sections starting at Title and Note, no cut at the break |
| H1 inside a tilde fence, then H2 inside a backtick fence | Tilde-fenced heading only | 2 | Opening and both fenced headings |
| `Scene Alpha\nText\nScene II\nMore` | Scene II | 0 | Scene Alpha and Scene II |

The [Rust outline](../src-tauri/src/services/document_store/outline_navigation.rs#L110) also recognizes Scene Alpha. Its alphanumeric suffix rule differs from the client's digit/Roman-numeral pattern. Both outline parsers create position-dependent IDs. A new paragraph before the same marker changes its ID. AI section IDs are ordinal. None is a safe metadata key.

**Proposed default to validate with authors.** A nonblank unmarked chapter has one scene, an empty chapter has zero. Explicit breaks divide prose runs. Headings remain navigation landmarks unless the author elects to use them as boundaries. Treat legacy headings and plain labels as reviewable candidates. Preview old and new counts without rewriting files on open. Keep blank planned scenes explicit. Decide how to distinguish thematic rules, front matter, Setext headings and existing break conventions before automatic conversion. Ignore fenced examples, including tilde and longer fences. Test leading, trailing and adjacent delimiters, with every separator and blank line assigned exactly once.

**Storage recommendation.** Keep prose in its current Markdown file. Prefer an optional versioned scene collection inside the existing chapter JSON, containing IDs, author metadata, anchor evidence and a source version. Derive ranges for the current draft. Use editor changes to track ordinary edits, verify anchors after external changes and request reconciliation for ambiguous, missing or duplicate matches. Preserve unresolved records. Never attach them to the nearest paragraph by guesswork. Ensure a chapter can still be opened and copied when optional scene data is invalid.

## 3. Outline navigation and manuscript organization

The [live outline](../src/app/StoryWriterUI.tsx#L5638) parses only the active manuscript buffer. Its [buttons](../src/features/editor/outline-navigation.tsx#L18) show markers and line numbers. A chapter without landmarks has no rows. The project tree separately supports [dragging within one story](../src/app/StoryWriterUI.tsx#L1256) and [move commands](../src/app/StoryWriterUI.tsx#L6664). Moving up and down already has a non-drag alternative. The current drop operation inserts at the target's old index, which puts downward moves after the target and upward moves before it. Display an explicit insertion location.

**Reproduced — wrong caret on CRLF.** Open `The winter ferry.\r\n\r\n---\r\n\r\nThe crossing.` and click the outline break. In both desktop and compact Chrome the selection head was 21. CodeMirror reported the third line starting at 19. The [jump helper](../src/features/editor/editorExtensions/outline-navigation.ts#L14) clamps a raw position directly against a normalized document. The [evidence navigator](../src/shared/components/ManuscriptEditor.tsx#L363) already converts line endings and verifies the quote. A separate `🌖é\r\n---\r\nB` probe gave positions 8 in the Rust outline (UTF-8 bytes), 5 in the client (raw UTF-16) and 4 in CodeMirror. The visible jump uses the client path.

**Recommendation.** Share a tested, bidirectional raw-source/editor offset conversion. Qualify each jump with project, owner, version and target. Open the target tab, wait for the matching editor and verify before selecting. A stale click must refresh or offer review. Add a story-wide outline beside the current document view, overlay all open drafts including intentionally empty ones, and show unreadable chapters as unavailable. The chapter row keyboard finding is in [section 9](#9-interface-accessibility-and-large-manuscripts).

## 4. Timeline and chronology

Story position, the world timeline, the year being browsed and the evidence cutoff are different concepts. [Story anchors](../src/app/StoryWriterUI.tsx#L647) are strings. [Timeline events](../src-tauri/src/models/timeline.rs#L7) have IDs, date modes, an optional year and a relative event reference. The [chronology validator](../src-tauri/src/services/timeline.rs#L1) rejects missing parents and cycles. [Evidence classification](../src-tauri/src/services/world_store/fact_policy.rs#L129) treats uncertain events conservatively and requires exact dates for scene eligibility. Calendar labels do not provide scene-level dates.

**Reproduced — relative year.** For an event named Flood in year 1200 and offset +5, the [creation preview](../src/app/StoryWriterUI.tsx#L2855) calculates 1205. Executing the [serializer](../src/app/StoryWriterUI.tsx#L6539) and [reader](../src/app/StoryWriterUI.tsx#L659) produced `relative:Flood:5` and year **5**. The [view year](../src/app/StoryWriterUI.tsx#L5855) and [timeline markers](../src/app/StoryWriterUI.tsx#L4851) consume that number. Labels can be duplicated or renamed. The separate [event form](../src/app/StoryWriterUI.tsx#L4988) offers exact, approximate and unknown, with no relative-parent picker, although that mode exists on disk. Changing a loaded relative event to exact can retain its old parent through the original-object spread and fail validation.

**Recommendation.** Reference stable event IDs with an explicit offset and resolution state. Keep legacy strings readable. Resolve only unique, valid references, flag ambiguous labels and preserve the original on failure. Recalculate after event edits. A flashback should keep its own date after a move. Unknown time, an approximate year, or an unresolved dependency must never silently become an exact cutoff or default to the browsing year. Keep narrative order independent of chronological sorting.

## 5. Characters, locations and worldbuilding

[World entries](../src-tauri/src/models/world_entry.rs#L7) carry an ID, category, aliases, status and notes. [Entity links](../src-tauri/src/models/entity_link.rs#L7) identify text mentions. [Link resolution](../src-tauri/src/services/context/inline_entity_links.rs#L56) verifies a source, quotation, field, document and world entry against the current text. [Link edits](../src-tauri/src/services/context/inline_entity_links.rs#L244) guard the source and update the link list in the original JSON. The [viewpoint picker](../src/features/search/scene-policy.tsx#L16) takes world entries. A textual mention establishes neither presence in a scene nor knowledge of an event.

**Risk.** Copying a link unchanged across chapters leaves its owner wrong. Searching for its words alone can silently select another speaker or a repeated line. A fact quoting that passage may still refer to the old chapter. A deleted world entry may also be restored later.

**Recommendation.** Store optional POV, location and participant references separately from mentions, by world-entry ID. Accept custom categories and allow unknown or offstage roles. For a move, transform fully contained links using the exact edit map and revalidate their target quotations. Flag crossing spans, ambiguous duplicates, missing entries and external fact citations for review. Do not change an approved claim's provenance without review. Test aliases shared by two characters, a place mentioned but never visited, deletion and restoration, and repeated text on both sides of the move.

## 6. Story memory, search and AI context

[Search](../src-tauri/src/services/search/memory.rs#L69) overlays open drafts on qualified chapter owners and searches body, title, status, kind and story. [Retrieval](../src-tauri/src/services/search/retrieval.rs#L126) divides passages by text boundaries. [Evidence](../src-tauri/src/models/story_memory.rs#L11) includes source identity, field, version, quote and neighbors. The [search panel](../src/features/search/project-search.tsx#L69), [fact review](../src/app/StoryWriterUI.tsx#L8860) and [model request](../src/features/ai/ai-operation.ts#L372) have separate policy state. The model starts in research mode. Applying a year in one surface does not establish a saved scene for the others.

The [model scope](../src-tauri/src/services/ai_harness/memory_scope.rs#L290) blocks a scene request without a cutoff. It filters [eligible structured facts](../src-tauri/src/services/ai_harness/memory_scope.rs#L648) and [events](../src-tauri/src/services/ai_harness/memory_scope.rs#L685). Free prose can still contain later developments. The [request preview](../src-tauri/src/services/ai_harness/disclosure.rs#L102) binds the approved request. [Continuity comparisons](../src-tauri/src/services/continuity/section_evidence.rs#L96) use detected sections, and [budget splitting](../src-tauri/src/services/ai_harness/document_sections.rs#L175) may subdivide them. On the toolbar example in section 2, the direct comparison helper sees only one section and returns no cross-section pairs. This does not prove that a model would miss a contradiction.

**Recommendation.** Use the active scene to propose a visible policy, with explicit research and override choices. Show where the date and viewpoint came from. A mixed-year selection needs a per-scene assessment or a stated limitation. Never apply the final scene's cutoff across the whole chapter by default. Keep approved source exclusions, local-only settings and preview limits in force. Show private planning notes separately and leave them out of model input and prose exports by default.

Retain passage-level citations. Carry the parent scene ID and exact covered ranges through any number of model chunks. A chunk is a temporary budget unit. Changes to ordering, ownership, approved facts, date or viewpoint must invalidate affected previews, cached results and continuity decisions even when the underlying words are identical. Revalidate on review and before applying edits. Keep ambiguity visible and generated summaries optional and reviewable. Test the complete workflow offline with deterministic responses.

## 7. Writing statistics and progress

**Reproduced — token counts.** For `rock''roll more` the [client counter](../src/App.tsx#L282) reports three words and the [Rust counter](../src-tauri/src/services/project_store/project_lifecycle.rs#L859) reports two. One accepts an internal apostrophe only between word runs, the other keeps a sequence of apostrophes in a token. [Save acknowledgement](../src/features/editor/multiple-document-tabs.store.ts#L190) can replace metrics for a matching generation. [Opening](../src-tauri/src/services/project_store/project_lifecycle.rs#L203) reads persisted counts, so external edits or a future counter change can leave stale values. The [status bar](../src/app/StoryWriterUI.tsx#L2480) displays document totals. There is no equivalent author-facing story target or daily writing ledger in the paths reviewed.

**Recommendation.** Publish one counting policy with shared fixtures for headings, links, code, apostrophes, combining marks, non-Latin scripts and blank text. Explain whether the metric counts prose or Markdown source. Recompute stale values without changing files merely by opening them. Derive each story total from one current version per qualified owner, preferring drafts. Incomplete inputs need a coverage indicator. A move must conserve total prose. Undo and recovery must not count words twice. Defer daily goals and streaks until snapshots, imports, deletions and transfers can be distinguished from writing.

## 8. Structural editing, persistence and recovery

**What can be reused.** [Reorder](../src-tauri/src/services/document_store/chapter_organization.rs#L97) checks a complete permutation and owner-qualified guards. [Open and closed chapters](../src/features/editor/rename-and-reorder-chapters.api.ts#L97) get baselines differently. [The save journal](../src-tauri/src/services/project_store/atomic_write.rs#L266) verifies each previously read value, journals the intended bytes, then publishes with conflict checks. [Draft records](../src-tauri/src/services/document_store/draft_recovery.rs#L14) protect title, content, disk version and session generation. [Trash](../src-tauri/src/services/document_store/trash.rs#L154) retains both chapter files. These protections are valuable, but each covers a different failure mode.

**Reproduced — grouped revision barrier.** Begin one save transaction, call [stage_revision](../src-tauri/src/services/revisions/revision_history.rs#L102) for B, then for C in the same project. The second call returned `Duplicate or already prepared save target.` Each [snapshot](../src-tauri/src/services/revisions/revision_history.rs#L128) independently stages `revisions/manifest.jsonl`. The journal correctly rejects a duplicate path. This probe never committed. Removing that guard would risk losing a history row.

**Additional risks from code review.** [Normal manuscript saves](../src-tauri/src/services/project_store/project_lifecycle.rs#L599) create milestones on body or title change. [Manuscript restore](../src-tauri/src/services/revisions/revision_history.rs#L241) restores one body's text. A metadata-only scene edit, order change or paired transfer cannot be reconstructed from that history. Draft records have no scene metadata. A pending edit in either tab, a stale private draft after a move or a late autosave could reintroduce moved prose if the new operation ignores those baselines.

**Proposed safe sequence**

1. Preview the exact source and destination ranges, separators, metadata and affected references. Lock the intended operation to reviewed owner IDs, versions and tab generations. Allow cancellation without changes.
2. For the first iteration require both affected drafts to be saved or explicitly resolved. Check background tabs and in-flight saves. Do not discard unresolved recovery copies. Keep single-document editing and undo usable offline.
3. Under the existing writer lock, verify owners, uniqueness, source text and both baselines. Compute both new bodies and JSON records together. Preserve unrelated fields, newline style, whitespace and Unicode. A move retains the scene ID. A split needs a new ID and a reviewed metadata assignment. A merge must preserve the retired ID and conflicting metadata in history.
4. Stage an operation group with before-images for all affected bodies, metadata and order. Build the revision manifest once. Include all changes in the same journal. Do not implement a move as two saves or as copy followed by delete.
5. After acknowledgement, advance only matching generations. Reconcile stale recovery records, invalidate affected links and previews, and preserve typing that arrived after submission. On interruption, complete recovery or report a conflict with both sides preserved.
6. Offer a grouped, previewable reversal that checks the latest versions again. Require review when either side changed. Test interruption at each publication boundary and during reversal. Verify original bytes, scene ownership, counts and citations after reopening.

## 9. Interface, accessibility and large manuscripts

**Reproduced — keyboard access.** In the active [chapter row](../src/app/StoryWriterUI.tsx#L551) the clickable draggable element rendered as a `DIV` with no role and `tabIndex = -1` for both stories at 1440 × 1000 and 800 × 600. Its rename and delete buttons are separate actions. The [story header](../src/app/StoryWriterUI.tsx#L1333) handles keys, and outline rows are buttons. Existing menu moves do not give the chapter's main activation surface a tab stop. The [accessibility smoke test](../tests/e2e/accessibility-basics.spec.ts#L10) covers the home palette.

**Recommendation.** Use a focusable open action beside independent row controls, or a fully keyboard-operable tree with managed focus. Support explicit move before, after and into chapter actions, including empty destinations. Announce the new position and restore focus after a move, cancellation, error or deletion. Verify compact panels, focus mode, long names, duplicate titles, zoom and screen reader output. Keep the existing sidebar and editing surface.

### Local measurements

Synthetic single-chapter samples used ten copies of a ten-word sentence per block with blank lines and a separator. The browser fixture added a three-word opening. The control replaced each `---` with `...`, keeping line count and length. All visible edits were confirmed. The tests used the Vite development build, desktop Chrome, one worker, the real editor and sidebar, and the [offline command bridge](../tests/e2e/story-memory.spec.ts#L5).

| Approximate words | Outline rows | Client counts + outline, median / p95 ms | Key to second animation frame, median ms | Same browser measurement with zero outline rows, median ms |
| ---: | ---: | ---: | ---: | ---: |
| 10,000 | 100 | 0.47 / 0.77 | 14.7 | 12.9 |
| 50,000 | 500 | 2.44 / 2.95 | 68.3 | 56.1 |
| 200,000 | 2,000 | 11.88 / 15.64 | 241.1 | 241.9 |

Node 22.14 ran the actual client count functions and outline parser together, with four warmups and 25 measured iterations. Chrome typed at the start of the document, with two warmups and 11 measured keys per size. The browser interval runs from keydown to the second animation-frame callback. It includes scheduling and rendering work and is only a responsiveness proxy. The 50,000-word runs had individual samples exceeding 470 ms. These are small local samples, not native desktop or production-build guarantees. A novel spread over many small chapters has a different workload.

**Interpretation.** Large single chapters are slow even with zero outline rows. Virtualizing the outline alone is unlikely to solve this. Profile the [full-text edit path](../src/App.tsx#L781), [editor updates](../src/shared/components/ManuscriptEditor.tsx#L203), [formatting](../src/features/editor/formatted-markdown-editing.extension.ts#L103), context work and React commits separately. [The outline](../src/features/editor/outline-navigation.tsx#L37) renders every item. [Chapter reorder](../src/features/editor/rename-and-reorder-chapters.api.ts#L68) gathers guards for the whole story, reading each closed chapter, and the backend stages a body dependency and metadata per chapter. Do not repeat that work per keystroke or drag event.

Measure warm and cold story opening, key latency at the beginning and end, navigation, autosave, reorder and recovery in a release desktop build. Compare one long chapter with the same words across 100 and 500 chapters. Record median, p95, long tasks, file reads and journal sizes. Prefer incremental updates for the edited chapter, cached summaries for closed chapters and cancellable background work. Keep the index rebuildable.

## 10. Test coverage and project compatibility

**Reproduced — extra sidecar fails loading.** Create a disposable project and put `{"scenes":[]}` in `stories/story-main/manuscript/chapter-1.scenes.json`. [The directory reader](../src-tauri/src/services/project_store/project_lifecycle.rs#L723) parses every JSON file there as a full manuscript document. Reading the workspace failed with “missing field `id`”. Do not introduce that layout without changing the reader and addressing older builds.

**Other constraints.** A new story initializes [outline.json as an empty array](../src-tauri/src/services/document_store/create_stories.rs#L53). The [long-form stress runner](../src-tauri/src/services/stress_runner/long_form_generation.rs#L1112) writes an object with scenario fields at the same relative path in generated projects. Neither shape establishes an author-owned schema. The [journal](../src-tauri/src/services/project_store/atomic_write.rs#L233), [backup inventory](../src-tauri/src/services/project_store/backup.rs#L104), trash and revision companion rules each recognize specific paths. A file accepted by one can still be missed by another.

Prefer optional additive metadata within the current `1.0.0` layout. [Ordinary guarded saves](../src-tauri/src/services/project_store/project_lifecycle.rs#L885), [structural merges](../src-tauri/src/services/document_store/structural.rs#L18) and link edits preserve unknown top-level fields. This is encouraging, not proof of compatibility for all writers. Test older clients changing prose while preserving now-stale metadata. Preserve unknown nested fields and future versions. Avoid an automatic rewrite on open. If a required incompatible layout emerges, plan a deliberate migration with verified backup and rollback. Keep authored information in local files. SQLite can cache derived data only.

### Verification performed

| Fresh offline checks | Result |
| --- | --- |
| `npm run test:unit` | 452 passed in 166 files |
| Rust library tests | 45 passed |
| 15 selected Rust integration targets | 106 passed |
| `npm run test:e2e:smoke` | 24 passed across desktop and compact Chrome |
| Temporary diagnostics | Compared parsers, offsets, counts and time helpers. Exercised project storage, actual editor jumps, chapter focusability and six browser timing cases. |

The selected Cargo targets were `ai_save_recovery_tests`, `context_assembly_tests`, `continuity_audit_tests`, `create_chapters_tests`, `import_export_tests`, `markdown_projection_tests`, `outline_navigation_tests`, `project_tests`, `project_tree_navigation_tests`, `rename_and_reorder_chapters_tests`, `revision_history_tests`, `search_tests`, `time_aware_world_state_tests`, `word_and_scene_counts_tests` and `world_chronology_tests`. Run `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib` for library tests and repeat `--test <target>` for the integration set without `--lib`. The [Playwright configuration](../playwright.config.ts#L18) defaults to a Linux executable. The initial launch failed on Windows. Setting `PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH` to the installed Chrome executable for the test process resolved it.

The temporary probes were removed. Results describe this revision. No live inference, packaged desktop test, screen-reader session, full release gate or new-feature crash testing was performed. Passing existing tests does not establish agreement between independent consumers. For example, [the count test](../src/features/editor/word-and-scene-counts.test.tsx#L15) explicitly expects two scenes for two headings, while [outline tests](../src/features/editor/outline-navigation.test.tsx) cover different inputs.

### Regression cases to add before enabling structural changes

| Area | Test and required observation |
| --- | --- |
| Boundaries | Run one fixture corpus through TypeScript and Rust, including all four samples in section 2. Compare ranges, labels, counts and lossless reconstruction. Exercise model windows smaller than one scene. |
| Navigation | Raw LF, CRLF and mixed lines with emoji and combining marks. Jump across tabs, edit during navigation, and verify the selected source or an explicit stale result. |
| Identity | Same chapter IDs in two stories, repeated titles and identical passages. Insert near the top, rename, reorder, copy, split, merge, move and reopen. Verify every surviving ID and retired reference. |
| History and recovery | Change either file externally, race autosave, deny a write and interrupt after each staged publication. Recover and reverse a group. Verify no silent overwrite, duplicate prose or lost later typing. |
| Chronology and context | Compare a flashback with a later scene, ambiguous event labels, cycles, approximate dates, deleted POVs and excluded sources. Verify scope disclosure, stale previews and no inferred character knowledge. |
| Relationships | Move a linked mention, a crossing span and a fact's source quotation. Verify correct owner or visible review. Rebuild the cache and repeat. |
| Counts and order | Restore B after creating C, test stale saved counts and empty drafts, then save and reopen. Require deterministic ordering and stable totals. |
| Compatibility | Open old projects without writes. Round-trip optional metadata through text saves, link changes, rename, reorder, trash, verified backups and revision restore. Preserve private notes outside ordinary export. |
| Accessibility and scale | Complete the workflow with keyboard only at both widths. Repeat at scale with native storage, a hidden sidebar and many closed chapters. Compare against the same benchmark before optimizing. |

## Recommended delivery order

1. **Resolve existing inconsistencies.** Agree on boundary and word-count fixtures, fix raw/editor offset conversion, relative dates, qualified selection and restoration ties. Establish a native performance baseline.
2. **Ship a read-only story outline first.** Show draft-aware scenes and uncertain legacy markers. Add accessible navigation, stable identity on explicit adoption and optional scene metadata. Make metadata edits recoverable before exposing them.
3. **Enable reversible organization.** Add grouped history, conflict review and interruption tests, then enable split, merge, reorder and same-story cross-chapter moves. Use the same operations for keyboard and drag interactions.
4. **Connect the existing intelligence features.** Expose scene-aware search and reviewed request defaults, source-linked continuity coverage, and consistent progress totals. Verify offline behavior before any optional model evaluation.

Defer a corkboard, plot-thread graph, full timeline redesign, cross-story transfers, daily goals and AI pacing analysis. Each would depend on the same identities and edit history. A useful first milestone is complete when a writer can move a dated, linked flashback, find it again offline, audit exactly the intended passage and reverse the move after reopening the project.
