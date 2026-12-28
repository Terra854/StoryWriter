# Story memory and retrieval audit

Reviewed StoryWriter at `1f5f2b4` on 2026-12-27. This is an engineering assessment of the desktop authoring paths. The tests used disposable projects, the native desktop commands and an offline provider double. No author's project, live model or external inference service was used.

## Implementation follow-up

The sections from “Decision” onward describe the original review at `1f5f2b4`. Source line references there refer to that revision. The updated author workflows are in [Author workflows](author-workflows.md) and the storage rules are in [Project format](project-format.md).

On a fresh Windows debug desktop run, two stories with identical chapter IDs and passages produced distinct findings. Ignoring one survived reopening and left the other open. An ambiguous legacy selection stopped before any provider call. Both direct and section audits exercised permitted follow-ups and denied requests with a scripted local provider. Separate desktop checks covered blank drafts, Unicode jumps, external edits, cache loss, fact review and restoration, offline reopening and export.

The [fixed retrieval test](../src-tauri/src/services/search/memory_tests.rs) used five labeled passages, a consistent control and a second, excluded story containing all five markers. All five literal targets were reachable. All five ranked searches returned the intended passage within the first five results under a 2,048-byte budget. There were zero missed targets, wrong-story matches, stale citations or false citations on this small lexical corpus. These checks measure retrieval and evidence handling. They do not establish literary judgment, paraphrase recall or live model quality.

### Alternate names in ranked evidence

When a question names a world entry unambiguously, the offline ranker can now return a manuscript passage that uses another name supplied by the author. For example, asking about a character by name can find a chapter that uses only their nickname. The preview identifies this as an **alternate world name or alias** and quotes the manuscript verbatim. A direct phrase match takes priority. Literal Find continues to use the exact wording entered.

The ranker uses only the catalog already approved for that request. It checks ownership in both the question and the passage, so a shared nickname or a different, longer name cannot supply the match by itself. A separately approved fact with no access to its entry’s aliases supplies no private nickname. Expansion considers labels with at least three alphanumeric characters and at most 128 UTF-8 bytes. More than 24 distinct alternatives disables expansion for that query. The existing passage and byte budgets still apply.

This lexical mode helps with names the author has recorded. It cannot infer unrelated paraphrases, a speaker’s identity, or what a character knows. A matched name is a retrieval clue and requires review.

### Offline semantic evidence

Optional semantic search compares the query and each permitted passage with a locally installed English embedding model. It reuses the source filters, draft overlays and scene rules from literal Find. With either mode, a dated fact restricted to specific viewpoints is omitted until the chosen viewpoint has learned it. Free-form writing can still disclose events that have no structured knowledge record.

The [passage ranker](../src-tauri/src/services/search/retrieval/related.rs) retains cosine similarities of at least 0.30 and breaks ties by current story, source and location. A high similarity can still refer to an unrelated person or an opposite claim. Check the exact quote before drawing conclusions. An unavailable model or unusable query produces an explicit error. Passage vectors are discarded after scoring. Reopening another page repeats the scan, which can cost time on large projects.

The ordinary tests use a deterministic encoder and never depend on installed weights. In a separate manual check with the installed model and a disposable project, the query “automobile” ranked “The car sped down the highway.” first at cosine 0.49. Its UTF-16 position after an emoji and a CRLF line break passed source revalidation. A literal search for the same query returned zero occurrences. This small example demonstrates navigation and wording variation. It cannot establish general retrieval quality.

### Character knowledge and AI disclosure

A scene with a viewpoint can use a restricted fact from its recorded learning year onward, subject to validity and authority. Disputes are resolved before applying the knowledge filter. A hidden competitor cannot make a visible claim conclusive. A missing viewpoint cannot supply a restricted fact. The author can still inspect and correct the original records. [Connection checks](../src-tauri/src/services/world_store/fact_context_tests.rs) exercise invalid targets, cause cycles, dates, version checks and history restore.

The AI preview combines ordinary ranking and optional meaning matches within one byte budget after resolving required pins, exclusions and scene restrictions. Changing a learning year invalidated an earlier approval even when the cited words stayed the same. In a separate [disclosure check](../src-tauri/tests/ai_disclosure_tests.rs), the local model found “car” in an allowed draft while an excluded draft contained “automobile” verbatim. A test provider captured the permitted quotation and no excluded text. The ordinary test substitutes an absent model and verifies that dispatch is blocked.

To repeat the optional local checks after installing the search model, use a fresh PowerShell session. These commands use synthetic material without a live chat server.

```powershell
$env:STORYWRITER_TEST_SEMANTIC_MODEL = '1'
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib installed_ -- --ignored --nocapture
cargo test --locked --manifest-path src-tauri/Cargo.toml --test ai_disclosure_tests explicit_profile
```

### Desktop timings after implementation

Times are in milliseconds, using the same synthetic bodies and desktop commands as the [original measurements](#local-measurements). The cold column records one first query per size with no reusable index records. Other columns report the median of five warm trials. No inference was involved.

| Chapters + entries | Cold rebuild + absent query | Warm absent | Warm common | Assemble 0 | Assemble 5 | Assemble all | Active preview | Project preview |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 + 5 | 130 | 9 | 11 | 6 | 7 | 7 | 6 | 10 |
| 25 + 25 | 466 | 24 | 35 | 13 | 14 | 19 | 12 | 36 |
| 100 + 100 | 1,913 | 84 | 107 | 42 | 44 | 60 | 34 | 132 |

At 100 chapters, whole-project preview fell from 726 to 132 ms and assembly with all entries matching fell from 694 to 60 ms. Assembly kept 18 entries and reported 82 omissions. Common search fell from 147 to 107 ms for the first 50 results. Search now checks versions across more fields. A warm miss rose from 15 to 84 ms, active preview rose from 16 to 34 ms and zero-match assembly rose from 28 to 42 ms. Cold indexing ran off the UI thread and took about 1.9 seconds including the query. These tradeoffs warrant further measurement on varied manuscripts and release builds.

## Decision

**Start with reliable source identity and passage retrieval.** A useful first milestone is answering “Where did we establish that?” across permitted chapters, with a link to the exact wording in each source. Use the same evidence for chat, selection edits and continuity. Defer automatic canon extraction, embeddings and character-knowledge predictions until source identity, freshness and review are dependable.

The most serious failure was reproducible with two ordinary stories. Ignoring a warning in one story suppressed the same warning in the other. Other tests showed a deleted character's link attaching to a new character and a section audit failing to fetch a record that a whole-chapter audit retrieved. More context or a different model would leave these failures in place.

### Recommended delivery order

| Order | Work | Evidence to move on |
| --- | --- | --- |
| 1 | Repair story identity, selection and passage locations (findings 1–4). | Two stories with overlapping IDs stay isolated. Reordering, deletion and Unicode edits never open a silently wrong passage. |
| 2 | Add read-only, source-linked lookup and shared retrieval (7–10). | Ask about an earlier chapter with no matching world entry. Retrieve a permitted passage, open it and show what changes when the chapter is excluded. Repeat on both audit routes. |
| 3 | Connect time and reviewed facts after resolving provenance and recovery (5–6). | An author can distinguish a fact from a proposal, inspect its origin and reverse a change. A dated assertion does not leak into an earlier scene as established truth. |

Two product choices affect the next design. I recommend defaulting extra chapter retrieval to the **current story within the approved scope**, with other stories explicitly selectable. I also recommend separate **author research** and **scene-aware** behavior. Research may search across the permitted timeline. A scene-aware answer needs a known cutoff and viewpoint, and should state uncertainty when either is missing. These are proposed defaults, not existing guarantees.

### What exists today

| Layer | Reuse | Boundary today |
| --- | --- | --- |
| Author files | [Workspace loader](../src-tauri/src/services/project_store/project_lifecycle.rs#L97), [chapter metadata](../src-tauri/src/models/manuscript_document.rs), Markdown and disk versions | Chapter order, status and links exist. A story can have a timeline hint. There is no general scene-to-event, viewpoint or knowledge-state mapping. |
| Worldbuilding | [Entry metadata](../src-tauri/src/models/world_entry.rs), [facts](../src-tauri/src/models/world_fact.rs), [calendar and timeline](../src-tauri/src/services/world_store/timeline_events.rs#L108) | Notes, aliases, status, pins, dated claims and relative events exist. Their authority and temporal applicability differ across readers. |
| Author lookup | [Project search](../src-tauri/src/services/search/index.rs#L24), [peek cards](../src-tauri/src/services/context/entity_peek_cards.rs#L21), [inline mentions](../src/features/context/inline-entity-links.store.ts#L11) | Search scans documents. Mention highlighting and model context discovery run separate matchers. |
| Model input | [Disclosure](../src-tauri/src/services/ai_harness/disclosure.rs#L274), [assembly](../src-tauri/src/services/ai_harness/context_assembly.rs#L78), [budget](../src-tauri/src/services/ai_harness/budget.rs#L128) | An approved source can be available to request without its body being sent. Pins, automatic world matches and explicit requests supply bodies. The search engine does not retrieve passages for these calls. |
| Short-term memory | [Per-document UI sessions](../src/app/StoryWriterUI.tsx#L5672), [recent turns](../src-tauri/src/services/ai_harness/assistant_chat.rs#L2148), [rewrite planning](../src-tauri/src/services/ai_harness/assistant_rewrite_decomposition.rs#L262), [scene evidence](../src-tauri/src/services/continuity/section_evidence.rs#L166) | Recent messages, rewrite constraints and earlier-scene quotations help one session or operation. They are not durable, independently verified story facts. |
| Review | [Audit coverage](../src-tauri/src/models/continuity_audit.rs#L76), [issue state](../src-tauri/src/services/continuity/continuity_issue_state.rs#L25), [revision snapshots](../src-tauri/src/services/revisions/revision_history.rs#L67) | The app can locate multiple passages within one target and remember decisions. It cannot reliably attribute a decision to a versioned set of passages across documents. |

**Evidence labels.** *Observed* means a native command or the actual frontend helper produced the stated result. *Code review* means the implementation supports the conclusion, but the full user interaction was not reproduced. P0 blocks safe reuse across stories. P1 affects correctness or author control. P2 concerns performance, coverage or maintainability. These priorities are recommendations for planning.

## Findings

### 1. P0 · Review decisions cross story boundaries

**Observed.** Create two stories. Both start with `chapter-1`. Give both the same sentence and return the same quoted issue without an explicit provider ID. Ignore it in story A. Story B's first audit returned the same generated finding ID with status `ignored`. The [active-findings filter](../src/features/continuity/continuity-audit.store.ts#L56) only shows open issues.

The [story creator](../src-tauri/src/services/document_store/create_stories.rs#L24) uses story-local chapter IDs. [State lookup and upsert](../src-tauri/src/services/continuity/continuity_issue_state.rs#L68) use only document and issue IDs in a project-wide file. The [direct ID](../src-tauri/src/services/continuity/continuity_audit.rs#L1961) incorporates message and location. The [section ID](../src-tauri/src/services/continuity/continuity_audit.rs#L551) uses a different recipe. Neither includes story identity. A moved passage or paraphrased explanation can also lose its decision.

**Recommendation.** Use a project-qualified source key with source kind, story and document or world-entry ID. Bind a decision to a verified claim and sources, independently of wording or route. Recheck changed evidence. Resolve older states only where their owner is unambiguous. Preserve unresolved decisions for review instead of applying them to every match.

### 2. P1 · The author cannot select some chapters individually

**Observed.** With two first chapters, selecting `chapter-1` as additional context returned `invalid_scope` before any provider contact. This is a safe rejection. It also prevents an author from selecting just the intended chapter. [Checkboxes](../src/features/ai/context-selection-transparency.tsx#L213) use bare document IDs. [The backend](../src-tauri/src/services/ai_harness/disclosure.rs#L319) rejects ambiguous IDs even though the catalog and [permitted-source set](../src-tauri/src/services/ai_harness/disclosure.rs#L328) already know both components.

**Recommendation.** Carry the complete source key through selection, approval, pinning, follow-ups and evidence. Show story and chapter names together. Keep the rejection for ambiguous legacy requests. Never expand to project scope automatically.

### 3. P1 · Search positions and entity links can identify the wrong text

**Observed.** In `🌊 Élan. Nara rang twice. Nara came back.`, the first `Nara` is at editor range `[9,13)`. Search returned `[12,16)`. In `İ xx Nara`, the reported start was 7 versus editor position 5. [Search matches](../src-tauri/src/services/search/index.rs#L346) are byte offsets into a lowercased copy. Case conversion can change its length. The [UI](../src/app/StoryWriterUI.tsx#L6429) passes this offset to [CodeMirror](../src/shared/components/ManuscriptEditor.tsx#L336), which uses UTF-16.

The [persisted link command](../src-tauri/src/services/context/inline_entity_links.rs#L27) validates UTF-8 byte boundaries. After prepending `Seven. ` and saving, the original link still said `Nara` while its byte range selected `Éla`. Deleting the entry left that link in chapter metadata. Recreating a different character with the same name reused the ID and silently retargeted the stored reference. See [save](../src-tauri/src/services/project_store/project_lifecycle.rs#L487), [delete](../src-tauri/src/services/world_store/delete_world_entries.rs#L33) and [ID generation](../src-tauri/src/services/world_store/create_world_entries.rs#L26).

**Qualification.** The [current editor](../src/app/StoryWriterUI.tsx#L1811) recomputes decorations from labels, so this proves stale saved data, not that every live highlight goes stale.

**Recommendation.** Map normalized matches back to the original text before converting to UTF-16. Reuse the [range and quotation helpers](../src-tauri/src/services/ai_harness/text_edit.rs#L74). Store source version, exact quotation and enough nearby text to disambiguate repeats. Mark an ambiguous or deleted target unresolved. Prevent ID reuse from silently inheriting links. Test imports, reorders, edits, restores and external file changes.

### 4. P1 · Matching names do not establish identity

**Observed.** Two entries shared the alias `Nara`, one canon and one draft. The frontend [longest-label matcher](../src/features/context/inline-entity-links.store.ts#L11) chose the first equal-length match. Reversing input order changed the link. [Rust suggestions](../src-tauri/src/services/context/automatic_suggestions_projection.rs#L60) returned both, and both note bodies entered standalone assembly.

Dismissing one entry removed it from the suggestion command. A separate assembly of the same text selected it again. [UI dismissal](../src/app/StoryWriterUI.tsx#L6060) is local, and [assembly](../src-tauri/src/services/ai_harness/context_assembly.rs#L227) starts with an empty ignored set and no selection text. Dismissal is not an access control. The approved scope remains the boundary.

**Recommendation.** Use one resolver for editor mentions, previews and retrieval. Prefer a verified author link, preserve ambiguous candidates and offer disambiguation. Distinguish hiding a suggestion from excluding a source from this request. Show why each passage was selected.

### 5. P1 · Time, canon and character knowledge are different questions

**Observed.** For year 5, an accepted fact valid in years 1–10 and a proposed fact were both active. The broader `context_facts` also included an accepted fact valid in years 11–20. Rejected material was excluded. A separate update accepted two facts with the same ID, including an unknown status that also counted as active. A relative event with a nonexistent parent saved successfully.

The [year filter](../src-tauri/src/services/world_store/time_aware_world_state.rs#L12) intentionally separates availability from activity, as [its test](../src-tauri/tests/world_store/time_aware_world_state_service.rs#L89) confirms. [Peek cards](../src-tauri/src/services/context/entity_peek_cards.rs#L61) use another status policy. [Fact normalization](../src-tauri/src/services/world_store/edit_world_entries.rs#L410) checks date bounds but accepts arbitrary status strings and duplicate IDs. [Relative dates](../src-tauri/src/services/world_store/timeline_events.rs#L178) require a nonempty reference, without resolving the event graph. Deletion does not repair dependents.

**Observed boundary.** A unique fact value and a timeline event title were absent from search and the inspected model messages, even with project scope. The world note was available. [Chat](../src-tauri/src/services/ai_harness/context_assembly.rs#L204) and [continuity](../src-tauri/src/services/continuity/continuity_audit.rs#L1079) hydrate notes. A year-aware peek card does not imply a year-aware model request. This is a risk if a future retriever consumes all context facts, not proof that a future fact was disclosed.

**Recommendation.** Separate author approval, validity interval, narrative position, viewpoint knowledge and send permission. Treat unknowns as unknown. Let conflicting authorities coexist for review. Detect duplicate IDs, orphan references and cycles. A flashback or a chapter reordering must not retime an event or teach a character a secret.

### 6. P1 · Worldbuilding revisions cannot recover a fact-only edit

**Observed.** Changing only the facts of a world entry created a revision. Its snapshot held the unchanged notes and none of the previous fact values. [Saving](../src-tauri/src/services/world_store/edit_world_entries.rs#L92) correctly checks the disk version and stages notes, metadata and facts together. It passes only prior notes to [revision storage](../src-tauri/src/services/revisions/revision_history.rs#L67). [Restoration](../src-tauri/src/services/world_store/edit_world_entries.rs#L256) likewise restores notes. The normal [prose editor](../src/App.tsx#L831) preserves existing facts on save.

**Code review.** [WorldFact](../src-tauri/src/models/world_fact.rs#L7) carries a string source, status, dates and confidence, but has no typed passage, source version, extraction version or supersession link. An [append helper](../src-tauri/src/services/world_store/edit_world_entries.rs#L323) exists without a production caller found in the inspected source. Do not assume an end-to-end fact approval workflow exists.

**Recommendation.** Keep inferred candidates disposable and visibly distinct from author decisions. Before creating durable claims, provide review, rejection, provenance, undo and restoration of the complete accepted change. Preserve existing facts and unknown metadata. Keep authoring prose-first. A fact editor should not be required for ordinary writing.

### 7. P1 · Retrieval behavior changes with the workflow

**Observed.** In a two-story project with three chapters and one entry, I captured synthetic requests after the desktop's normal preview and approval. The provider double returned fixed replies. I checked the actual outgoing messages for unique source markers.

| Request | Evidence observed |
| --- | --- |
| Chat, active only | No omitted chapter title, world note or prior-turn marker. A request for a disallowed chapter resolved to `not_found`. No second send. |
| Chat, one other chapter selected | The catalog included the chapter title. Its body was absent on the initial pass. |
| Chat, whole project | A name match supplied the world note. A prior-turn marker was present. Another chapter's body appeared on pass two when explicitly requested by its catalog path. |
| Chat, open world note | The open edit replaced the saved body. A separate assembly with an intentionally blank active draft did not revive its saved mentions. |
| Direct continuity, whole project | The initial world catalog contained the entry title. An explicit request fetched the world note on pass two. An authorized manuscript path also worked when supplied by the double, although the initial audit catalog did not advertise chapter titles. |
| Two-section continuity, whole project | Returning `needs_context` for that same world entry produced four calls, no note body and two missing sections. Pinning the entry supplied its body on both calls and completed both sections. |

The [chat catalog](../src-tauri/src/services/ai_harness/assistant_chat.rs#L2392) includes chapters and world records. [Selection editing](../src-tauri/src/services/ai_harness/selection_edit.rs#L111) reuses assembly and follow-ups. [Direct continuity](../src-tauri/src/services/continuity/continuity_audit.rs#L201) starts with a world catalog, pins and explicit documents. It can process follow-ups. The [section prompt](../src-tauri/prompts/audit/continuity-section.md#L7) allows requests for missing evidence, but the [section validator](../src-tauri/src/services/continuity/continuity_audit.rs#L429) requires a successful findings envelope. [The loop](../src-tauri/src/services/continuity/continuity_audit.rs#L606) repairs against the same candidates. It correctly reports incomplete coverage when both attempts fail.

**Recommendation.** Share a bounded, scope-checked source resolver across these workflows. Distinguish available, selected, sent, cited, omitted and unresolved evidence. Use the same permissions during follow-ups and repairs. Provide an explicit stop condition for repeated, unauthorized or oversized requests. Test the same source request on both routes and assert the captured evidence, not just the response status.

### 8. P1 · A highlight is not yet a cross-document citation

**Observed.** A direct response with a fabricated quotation produced a successful envelope and an issue with an empty evidence list and no range. The editor did not invent a location. This is useful for human review. It is insufficient to promote the finding into memory.

**Code review.** [Direct evidence](../src-tauri/src/services/continuity/continuity_audit.rs#L1392) resolves against the active body. [Section findings](../src-tauri/src/services/continuity/continuity_audit.rs#L470) require a unique current quote and verify prior quotes against the supplied ledger. [Citations](../src-tauri/src/models/continuity_audit.rs#L76) carry section ID and start/end, without independent document identity or revision. [Record dispute handling](../src-tauri/src/services/continuity/record_disputes.rs) checks named records and literal values, with a narrow fallback for parallel statements. It does not establish general semantic equivalence.

The [UI stale check](../src/app/StoryWriterUI.tsx#L6009) compares the active draft to its audited text. Changing another chapter, a world note, an alias or the time interpretation alone does not participate in that check. A completed pass counts targets examined, not external evidence consulted.

**Recommendation.** Retain the helpful unverified-warning path, but never index it as fact. Attach provenance per claim and citation, support jumping to both source documents and invalidate dependent results when an input changes. Revalidate before displaying or applying a correction. Keep “no contradiction found”, “missing sources” and “evidence changed” distinct.

### 9. P2 · Project search is lexical and document-oriented

**Observed.** Two identical mentions in one chapter yielded one result. The [semantic command](../src-tauri/src/cmd/search.rs#L26) returned the same response as ordinary search. A search for a unique note term succeeded. A fact-only term and timeline title returned no results. With a missing world Markdown file a body search returned zero. With a missing manuscript body the command returned an error.

**Code review.** [Search](../src-tauri/src/services/search/index.rs#L24) rereads the workspace, filters documents, scans bodies and metadata, sorts by fixed field scores and title, then truncates to 50 by default or 200 at most. Its count is the returned count. [Manuscript](../src-tauri/src/services/search/index.rs#L167) and [world](../src-tauri/src/services/search/index.rs#L230) readers honor open buffers, including blank ones. They differ on read errors. There is no embedding or full-text index in this path.

**Recommendation.** Keep exact lookup and filters. Add passage results, source kind, match reason, coverage diagnostics and a clear way to see more matches. Benchmark an incremental lexical index against the existing scan. Consider an additional semantic ranker only for measured misses such as paraphrase. Never let relevance override scope or authorship.

### 10. P2 · Work grows before the evidence budget is applied

**Observed.** A 45,021-character entry containing the answer in its first sentence was omitted wholesale from standalone context assembly. The omission reason was recorded. Asking directly about an item does not guarantee a useful passage fits.

**Code review.** [Candidate hydration](../src-tauri/src/services/ai_harness/context_assembly.rs#L247) precedes [packing](../src-tauri/src/services/ai_harness/budget.rs#L128). Reading one world entry through [the details service](../src-tauri/src/services/world_store/edit_world_entries.rs#L56) also builds a workspace. [Preview](../src-tauri/src/services/ai_harness/disclosure.rs#L328) materializes allowed sources, even those only available for retrieval. [Authorization](../src-tauri/src/services/ai_harness/disclosure.rs#L523) recomputes the projection to detect changes. Repeated metadata enumeration is a plausible contributor to the measured growth. The timings below do not isolate its share.

**Recommendation.** Separate light source reads from UI responses, share one immutable operation snapshot, rank cheap candidates before expensive hydration and pack complete relevant passages with neighboring context. Preserve final rendered-budget checks, mandatory pins, snapshot validation and cancellation. Never silently shorten a required pin.

## Local measurements

Windows debug desktop, warm filesystem, native command round trips through WebView2. Each row used the same number of chapters and world entries. Each chapter contained 3,601 whitespace-delimited words, 18,809 ASCII bytes, with the common marker at the end. Each note contained 30 repetitions of a short phrase. Times are medians in milliseconds of five runs after one warm-up per operation. Project preview used an isolated saved test profile with a 32,768-token window. There was no inference. Preview and standalone assembly are different commands and their times should not be added.

| Chapters + entries | Search absent | Search common | Assemble 0 matches | Assemble 5 | Assemble all | Active preview | Project preview |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 + 5 | 3 | 10 | 5 | 10 | 10 | 4 | 11 |
| 25 + 25 | 6 | 41 | 10 | 21 | 65 | 7 | 71 |
| 100 + 100 | 15 | 147 | 28 | 61 | 694 | 16 | 726 |

At 100 chapters, common search returned 50 rows. Standalone assembly of 100 matches kept 18 and omitted 82. The 200-source project preview describes permission, not 200 transmitted bodies. Repeat with varied prose, cold storage and release builds before setting latency targets. These measurements justify examining redundant reads before introducing a model-based ranker.

## Boundaries for the next design

1. **Keep the files authoritative.** Preserve format 1.0.0 unless a migration is deliberately designed. Start with a rebuildable project-local cache of source identities, versions, passages, terms and mentions. [The SQLite helper](../src-tauri/src/services/db.rs#L7) defines tables but has no production retrieval caller in the reviewed paths. Do not assume it contains current story facts. [The summarization helper](../src-tauri/src/services/summarization.rs#L3) just slices the first 100 bytes and can cut a UTF-8 character. It is not a usable memory service.
2. **Filter sources before retrieval.** Preserve [the approved snapshot and scope](../src-tauri/src/services/ai_harness/disclosure.rs#L170). Apply them to titles, snippets, facts, summaries, counts, caches and follow-ups. Reauthorize changes. Restricted requests currently drop conversation history. Project chat can include up to 12 recent turns within [a separate budget](../src-tauri/src/services/ai_harness/assistant_chat.rs#L2148). Do not treat a previous answer as independent evidence.
3. **Separate the draft from saved knowledge.** Overlay current editor buffers, including empty text, without persisting drafts in a shared index. Invalidate after save, rename, reorder, delete, restore, external change or project switch. On cache corruption, rebuild or fall back to scoped reads. No cache rebuild should change a manuscript, fact or decision.
4. **Start with evidence the author can inspect.** Offer exact passage lookup across allowed chapters, world notes and explicitly approved facts. Explain rank and omissions. Keep inferred claims provisional and preserve conflicting evidence. Reuse the existing review surface. Retain the current [scene ledger](../src-tauri/src/services/continuity/section_evidence.rs#L166) as a local aid. Its short-sentence, word-overlap and quote limits can miss paraphrases and pronouns. It resets between audits.
5. **Evaluate before adding complexity.** Compare retrieval alone on labeled queries, then compare downstream answers on identical evidence. Track recall at a fixed passage count and byte budget, wrong-story hits, unsupported claims, exact jump accuracy, stale citations, latency and transmitted bytes. Count unresolved queries separately. Measure spoiler exposure and excluded-source disclosure independently from relevance.

## Reproduction and exit checks

Tests below describe the audit probes and proposed regressions. The temporary probes and their outputs are not application fixtures. A scripted provider can use the existing [offline audit provider pattern](../src-tauri/tests/command_contracts/large_task_decomposition_contract.rs#L22). No live model is required.

| Check | Setup and observable pass condition |
| --- | --- |
| Source identity | Create two stories with identical opening chapters. Ignore an identical warning in A, reopen, then audit B. B stays open. Select B from A without granting project scope. Only the intended chapter is available. |
| Passage stability | Include emoji, combining marks, expanding lowercase mappings and repeated phrases. Edit before a link, edit the quote itself and restore it. Every jump selects the intended original text or reports ambiguity. |
| Entity lifecycle | Give two people the same alias and reverse input order. Verify ambiguity. Delete and recreate one with the same name. Existing links must not acquire the new identity. |
| Authority and time | Combine accepted, proposed, rejected, expired, future and conflicting claims. Include an orphan event, a cycle and a flashback. Keep source history inspectable and prevent inferred or future knowledge from becoming current canon. Restore a fact-only change. |
| Route parity | Put one relevant fact in an unpinned entry. Return a context request until the note is supplied. Record actual bodies and coverage for both audit routes. Repeat outside scope, with a pin and with an oversized optional note. No unauthorized marker may appear. |
| Freshness and privacy | Change a supporting note after preview, after audit and while another tab is dirty. Blank the open version, remove the cache, reopen and switch projects. No stale evidence, hidden titles, silent disk fallback for blank drafts or copied private history. |
| Retrieval quality | Place a detail in an early chapter, refer to it by alias later and introduce a legitimate state change. Include an unrelated same-name character, a paraphrase and a consistent control. Score retrieval, citation and contradiction separately. |

**Verification performed.** Reran the 16 relevant Rust test binaries from the reviewed release build with isolated app data. All 163 tests passed. All 71 targeted frontend tests passed across 17 files. The additional desktop probes exposed gaps these passing suites do not cover. The provider double establishes what StoryWriter sends, retrieves and validates. It does not measure a model's accuracy, literary judgment or ability to infer a character's knowledge. No product code, project data format or model configuration was changed for this review.
