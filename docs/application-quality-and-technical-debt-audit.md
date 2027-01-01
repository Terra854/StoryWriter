# StoryWriter application quality and technical debt audit

**Decision before 014** — Take a short stabilization pass first. Protect unsent author input, distinguish evidence from interpretation in continuity review, and make AI approval estimates meaningful. Keep the current file format and editor. None of the exercised paths showed silent manuscript corruption or an automatic model edit.

Reviewed on 1 January 2027 against `main` at `10a3178`. The source checks used the current working tree, including existing local ignore and lint configuration edits. Desktop results come from the extracted Windows preview payload in an isolated WebView2 profile at 800 × 600. The test material was synthetic. The findings and source line numbers below describe the original audit. The follow-up records the changes made afterward.

## Implementation follow-up

- **A · Author input.** Unsent questions survive panel changes in the same project session. A replacement passage requires a fresh choice about the question. Home ignores out-of-order refreshes and removals. See the [author guide](author-workflows.md).
- **B · Continuity.** Source quotations and model interpretations are labeled separately. Both audit routes highlighted the planted contradiction. Three runs after correction retained a review question without recommending an edit. This check covers one synthetic scenario. See the [remaining limitations](functional-limitations.md).
- **C · AI approval.** Estimates include the rendered instructions, evidence and framing for the first request. Model readiness follows the selected profile and operation. See [model profiles](model-profiles.md).
- **D · Maintenance and evidence.** The [typed menu](../src/app/storywriter-ui/menu-bar.tsx) uses the shared command context. Obsolete commands and confirmed unused views were removed. Five TypeScript files still opt out of checking. The optional test UI has a locked dependency. See [checkpoint measurements](editor-scheduling.md#recovery-write-overlap) and the [desktop rehearsal](desktop-distribution.md).

The revised Windows release executable reached first contentful paint in approximately 3.8 seconds with a fresh WebView2 profile and 2.4 seconds on the next launch. In the two runs, project opening through the first automated visible edit took approximately 340 and 410 ms. Background tests were running. These are individual observations with uncontrolled OS caches. They establish neither a cold-start baseline nor a performance improvement.

## Priorities

P1 affects everyday author work or informed approval and should precede new features. P2 addresses a concrete inconsistency or a material regression risk. P3 covers tooling and preventive improvements. No P0 incident involving lost saved prose, unintended publication or a bypass of author approval was observed. The exercises below cannot rule one out across the whole application.

| Order | Priority | Finding | Evidence | Exit condition |
| --- | --- | --- | --- | --- |
| 1 | P1 | Unsent Assistant text disappears during ordinary navigation | Reproduced twice in the desktop UI | A return to the same conversation restores unsent text without attaching it elsewhere. |
| 2 | P1 | A false contradiction can enter review as verified and High | Three live runs on a consistent passage, two processing routes | Quote verification and author judgment remain distinct throughout review. The positive and negative controls both behave correctly. |
| 3 | P1 | Continuity approval understates the model input | Direct request, local server counters and code trace | Preview and execution use the same first-request calculation, including instructions and framing. |
| 4 | P2 | Model readiness differs across the Assistant and Continuity | Same named profile, same desktop session | Each operation states the selected model, its readiness and the next action. |
| 5 | P2 | A late refresh can resurrect a removed recent project on screen | Controlled out-of-order responses in the real store | A stale success or error cannot replace a newer result. |
| 6 | P2 | Menus advertise permanently disabled commands | 18 visible examples in the desktop workspace | Users can distinguish a missing prerequisite from an unavailable command. |
| 7 | P2 | Registered desktop commands disagree with current features and storage | Two live command responses, source and import checks | Each supported command has an owner, a consumer and a current contract test. |
| 8 | P2 | Core UI behavior sits behind large unchecked TypeScript files | Compiler experiment and source inventory | New and extracted feature boundaries compile strictly, with a shrinking exception list. |
| 9 | P2 | The automated gate misses important workflow failures | Green suite alongside live and controlled reproductions | Offline tests cover these failures, plus a repeatable desktop rehearsal. |
| 10 | P3 | Large initial bundle and a gap in measurements during recovery writes | Production build and 57 benchmark runs | Measure cold launch and input during checkpoints before optimizing. |
| 11 | P3 | The optional Vitest UI command fails on startup | Local invocation and lockfile inspection | The command works after a locked install or is removed from the supported scripts. |

## 1. Architecture and duplicated functionality

**Finding 8.** The project enables strict TypeScript, but six files opt out with `@ts-nocheck`. They span approximately 12,000 lines. The largest, [StoryWriterUI.tsx](../src/app/StoryWriterUI.tsx), contains roughly 9,800 lines covering menus, layout, assistant operations, continuity, editing and review. [App.tsx](../src/App.tsx) adds nearly 3,000 lines for project transitions, saving and other coordination. These are high-cost places to change how a long-lived operation interacts with a short-lived view.

A read-only compiler probe replaced the six directives with whitespace **in memory**, using the repository's TypeScript configuration. It produced 1,537 diagnostics, including 1,359 in the main UI file. Among them were 460 missing-property diagnostics, 379 implicitly typed bindings and 304 implicitly typed parameters. These diagnostics measure migration effort. They can cascade from a single missing type. The unmodified TypeScript build passed.

Start by giving the Assistant composer and model readiness rules explicit typed inputs and outputs. Next extract menu definitions and continuity presentation behind typed interfaces. Measure diagnostics after each extraction and keep large behavior changes separate. Preserve ownership checks on project changes and asynchronous completions. In Rust, [assistant_chat.rs](../src-tauri/src/services/ai_harness/assistant_chat.rs) and [continuity_audit.rs](../src-tauri/src/services/continuity/continuity_audit.rs) are also large, approximately 4,000 and 3,000 lines. Their request construction is a useful first extraction because the approval mismatch below gives it a measurable outcome.

## 2. Dead code and obsolete implementations

**Finding 7.** Two commands registered in [lib.rs](../src-tauri/src/lib.rs#L38) returned obsolete answers in the real desktop process.

- `working_menu_bar_status` reported that export was unimplemented. The current File menu offers compilation and the same process successfully published a reviewed Markdown edition.
- [load_all_lore](../src-tauri/src/cmd/project.rs#L43) returned an empty list after the normal guarded creation commands produced one world entry. It scans Markdown directly under `world/`. The workspace reported the entry and the files existed under [world/entries/](project-format.md#L37).

The active features used other paths. These results show obsolete interfaces that a future caller could accidentally adopt. Inventory registered commands, including renamed handlers, before retiring them. Retain the operator CLI and validate any compatibility consumers separately.

A TypeScript import walk started at `src/main.tsx` and both worker entry points, following resolvable static imports, re-exports, literal dynamic imports and type references. Of 514 tracked non-test source modules, 303 were reachable. Of the remaining 211, 88 were reachable from test roots and **123** were outside both walks. The largest groups outside the app walk were editor (58), stress tools (52), workspace (20) and worldbuilding (19). These are review candidates. Counts do not establish emitted bundle cost or account for external consumers and runtime conventions.

Check `src/app/featureRegistry.ts`, `src/features/editor/close-project-safely.tsx` and the old `src/features/workspace/working-menu-bar.api.ts` first. The [batch stress wrapper](../src/features/stress/batch-stress-testing.api.ts) is reachable from tests, yet its command is absent from the desktop registration. The in-memory compiler also flags unused `WorldEntriesMode`, `ContinuityMode`, `EmptyProjectMode` and `EmptyContextPanel` within the live shell. Review by feature, verify the replacement and remove only confirmed leftovers.

## 3. UI consistency and usability

**Finding 1.** Type a question in the Assistant without sending. Switch to another open chapter and return. The field is empty. Hiding the panel and reopening the Assistant independently reproduced the loss. A direction added through **Draft in steps** survived the chapter round trip. That dialog explains its project-session lifetime.

[AssistantChatView](../src/features/ai/assistant-chat.tsx#L159) owns the question in component state. The [workspace](../src/app/StoryWriterUI.tsx#L8938) conditionally mounts it and keys it by conversation. Keep unsent text in a project-session draft keyed by conversation, following [private drafts](../src/features/workspace/private-drafts.ts) and [writing directions](../src/features/ai/writing-drafts.ts) where appropriate. Exclude approval, selected passages, history and prior context grants. Clear only the submitted version. Test panel hide, chapter switch, cancelled review, project replacement, same-named chapters and slow completion after newer typing. Keep the private text out of project files and automatic model requests.

**Finding 6.** With a saved chapter and tested model, the workspace displayed 18 commands disabled by the static [unsupported reasons](../src/features/workspace/working-menu-bar.store.ts#L17) list. File and Edit had one each, View five, Selection seven, Story one and Window three. This excludes conditional actions such as Save all on a clean document. Examples include Revert chapter, Replace, Split editor, Select scene, Generate scene summary and Minimize. The Revert explanation says snapshots are unavailable even though revision previews exist.

Keep the visual design. Route suitable commands to existing reviewed actions, hide unsupported items unless a clear explanation helps, and retain conditional actions with specific guidance. Verify menu, shortcut and palette behavior from the same command definitions, with keyboard focus checks at both window sizes.

## 4. Cross-feature integration

**Finding 4.** An untested local profile answered two approved chat requests. The dedicated Continuity action then required configuration and validation. The same profile passed the Settings test and Continuity became available. This is a discoverability issue. Both workflows still used an explicit approval step for manuscript requests.

[Chat selection](../src/features/ai/assistant-chat.tsx#L986) accepts a matching selected profile or falls back to the first usable or first listed profile. [hasUsableModelProfile](../src/features/ai/model-connection-profiles.store.ts#L127) ignores the active ID and tests whether *any* profile is usable. The [continuity action](../src/app/StoryWriterUI.tsx#L7942) uses that broad check. This can make readiness ambiguous with multiple profiles. No wrong-destination send was observed.

Resolve the actual profile per operation, show required capabilities and link directly to the relevant test. Preserve intentional differences between plain chat and structured tasks. Cover passed, warning, failed, untested, missing and mixed profiles, including a selected failed profile beside a usable one.

The most useful working integration was search → exact selection → continuity evidence → editorial task → saved revision. After an edit the old highlights disappeared and the panel requested another audit. The notebook retained the original evidence. Carry the uncertainty of model claims across that same boundary, as described in area 7.

## 5. Data integrity and failure handling

**Finding 5.** A controlled store probe loaded the production [Home store](../src/features/home/start-from-home.store.ts#L22) with the actual Zustand implementation and deferred only its two API responses. Starting with one recent item, it began a refresh, completed removal with an empty list, then released the older response containing the item. The item reappeared in memory. The store applies both completions unconditionally. The [native listing](../src-tauri/src/services/project_store/recent_projects.rs#L36) reads a snapshot before probing paths, so a late result is plausible. The disk mutation has its own lock. This probe establishes a stale UI result, with no evidence of a deleted project or a rewritten history file.

Give refresh and mutation results shared ordering. Test two overlapping refreshes, refresh followed by removal, delayed failure after success and startup refresh followed by opening another project. Check the list, loading indicator and error together.

**Safeguards exercised in the Windows preview**

| Operation | Observed result |
| --- | --- |
| Reuse the earlier planning version after saving a private overview | Save conflict. Rereading returned the newer version. |
| Create a world entry using the category version from before category creation | Save conflict. Retrying with the refreshed version created one entry. |
| Publish a proof after changing a selected chapter | Rejected with the changed chapter named. No destination file appeared. |
| Create a backup and restore to a new folder | All 12 chapter bodies matched. The restored notebook task opened through the native reader. |
| Repeat after adding worldbuilding and planning | The 50-file copy restored all chapter bodies, the world summary, the private plan and one editorial task. |
| Alter only the disposable backup's planning file and restore again | Verification failed. The requested destination was absent. |

Keep these cases as regression tests. Extend the fault matrix to forced exit during journal recovery, drive disconnection and two open windows targeting the same folder. The [native close listener](../src/App.tsx#L2668) is registered asynchronously and exposes a retry on failure. The visible [Rust event handler](../src-tauri/src/lib.rs#L20) handles destruction and operation cancellation. Exercise an OS close during listener failure before drawing conclusions about that edge case.

## 6. Performance and resource efficiency

**Finding 10.** The production build emitted a 1,582.69 kB main JavaScript chunk, 500.00 kB gzip, and a Vite size warning. PDF code and its worker were separate assets. Measure launch, parse time and first editor input in the packaged app before splitting seldom-used panels. The size warning alone does not establish a startup delay.

The single-worker [production benchmark](../playwright.performance.config.ts) passed 57 checks across three repetitions with the offline desktop bridge. For typing, the values below are the median of three run-level p95 measurements from keydown to the second animation frame. They include browser scheduling.

| Synthetic typing case | Median p95 |
| --- | ---: |
| 50,000 words, one entry, straight apostrophe | 7.8 ms |
| 200,000 words, one entry, curly apostrophe, start of document | 15.7 ms |
| 200,000 words, 500 entries, curly apostrophe, end of document, CRLF | 22.5 ms |
| Same end position with dense verified annotations | 28.1 ms |

Across 2,670 measured keys, the largest total interval was 41.7 ms. Four long tasks were logged across the runs. No measured key overlapped the start of a recovery checkpoint. The [benchmark](../tests/e2e/story-memory.spec.ts#L907) checks the resulting text and records timings without a p95 regression assertion. Opening the 80-tab fixture accepted input in 111–113 ms and restored all tabs in 125 ms in each run. The native performance fixtures reported save 38 ms, open plus workspace 20 ms, project search 241 ms and context assembly 112 ms. These figures describe these fixtures on this machine.

Add a controlled checkpoint overlap case, report distributions on comparable runners and measure cold desktop launch separately. No sustained memory, battery, GPU or multi-hour session claim is supported here.

## 7. AI output quality with local Gemma 4

**Finding 2.** In the Windows UI the selected llama.cpp profile was `storywriter-gemma4-12b` at `http://127.0.0.1:8080/v1` with a 32,768-token window. Approvals were restricted to the active chapter. The preview excluded the other eleven chapters and conversation history. The final chapter's private sentinel was absent from the displayed previews. These checks examined the UI and local aggregate counters. They do not independently establish the contents of every transmitted byte.

| Exercise | Result |
| --- | --- |
| Name the ferry and its unspecified captain | The model returned Cormorant and correctly said the captain was unknown. |
| Identify the contradiction and quote both passages | Chat identified the key in the sealed vault and later in Mara's pocket. Both quotes were exact. |
| Audit the same two scenes automatically | One High issue in about ten seconds. The editor highlighted both relevant passages. |
| Correct the first scene and run automatic audit twice | Both runs flagged the closed vault at nine as inconsistent with remaining sealed until noon. Both labeled it High. |
| Run direct audit on the corrected text | Another High finding assumed opening the gate also opened the vault. The UI withheld its proposed correction and disabled diff actions. |

The positive control placed the sole key inside a vault sealed until noon, then used it at nine that morning. The corrected text put the key in Mara's pocket and sealed the empty vault. The later action unlocked the iron gate. The vault remained sealed. The two locations are distinct and the later time precedes noon. This single example demonstrates a repeatable false positive. It cannot estimate general model accuracy.

The [section instructions](../src-tauri/prompts/audit/continuity-section.md) already ask for compatible accounts to be omitted. [Evidence validation](../src-tauri/src/services/continuity/finding_evidence.rs#L207) establishes distinct anchored quotations. The [chronology check](../src-tauri/src/services/continuity/chronology.rs#L15) handles a narrow “never again” pattern with year cues. It does not resolve these time or object relationships. The [continuity view](../src/features/continuity/continuity-audit.tsx#L421) warns about chronology. The [review handoff](../src/features/review/queue-source.ts#L57) nevertheless labels the item “Verified continuity finding” and copies High into task priority. The false finding was previewed in that handoff and cancelled.

Show “Passages verified” separately from a proposed inconsistency. Require a clear incompatible property of the same entity in the relevant time interval before assigning automatic High priority. Treat ambiguous cases as questions, keep unsupported edits blocked and preserve both anchors. Test compatible before/until times, genuine violations, different objects, transfers, flashbacks and mistaken beliefs on direct and section paths. Use deterministic offline model responses for the gate and repeated synthetic live checks for model quality.

**Finding 3.** On the corrected direct audit the approval dialog showed **413 estimated input tokens**. The local server's cumulative prompt counter increased by **1,886** during that operation. Server counters are shared and affected by caching. The delta is corroboration only. The [disclosure implementation](../src-tauri/src/services/ai_harness/disclosure.rs#L651) starts from scoped content bytes and adds selected text and evidence. Only chat calls the dedicated first-request planner. [Continuity execution](../src-tauri/src/services/continuity/continuity_audit.rs#L1547) later renders system instructions, labels and workflow text. [Transport admission](../src-tauri/src/services/ai_harness/execution.rs#L20) checks the rendered messages. The observed discrepancy concerns informed approval, with no demonstrated window overrun.

Have preview and execution share the first rendered request plan. Display the first call separately from later sections, retries and unknown total cost. Check continue and selection workflows because they use the same generic preview branch. Test a near-limit window, mandatory pins and an instruction-heavy short passage. Compare the preview to the rendered budget for the same request without storing manuscript text.

## 8. Test coverage and blind spots

**Finding 9.** The [full local gate](../package.json#L19) exited successfully on Windows using Chrome. The configured browser matrix runs at 1440 × 1000 and 800 × 600 with a simulated bridge. Counts overlap and should not be summed.

| Check | Fresh result |
| --- | --- |
| Desktop validation fixtures, lint, TypeScript and Vite | Passed, with the bundle warning described above |
| Vitest | 884 tests in 219 files passed |
| Rust full suite | 765 passed, six ignored |
| Offline harness | 349 passed across 36 targets |
| Native performance subset | 36 passed |
| Browser smoke | 110 passed, 38 skipped |
| Separate production editor benchmark | 57 passed |

The six ignored Rust cases cover three optional semantic-model probes, two timing probes and a disposable native credential-vault trial. The 38 browser skips are 19 opt-in measurements across the two viewports. The separate benchmark ran those 19 three times on the desktop viewport only. It did not cover native WebView rendering.

Add these tests first, in the same changes as the corresponding fixes.

1. Enter unsent text, switch tabs, hide and reopen the panel, then close and reopen the project. Check both retention and isolation.
2. Feed explicit contradictory and compatible responses through the real evidence binder, editor highlighting and queue mapping. Assert evidence status, decision status, priority and edit eligibility separately.
3. Compare disclosure with the actual first rendered call for each workflow and route. Verify that a rejected or expired approval sends nothing.
4. Force stale success and failure ordering at the Home store. Exercise real command registration and payloads in a disposable desktop profile.
5. Rehearse source change after proof, restoration of private sidecars and altered-copy refusal together. Keep the ordinary suite independent of live endpoints, local scratch files and model downloads.

## 9. Dependency health and maintainability

**Finding 11.** Running `npm run test:ui -- --run src/features/ai/model-connection-profiles.test.tsx` in noninteractive offline mode failed at startup because `@vitest/ui` was missing. [package.json](../package.json#L32) advertises the script. The lockfile references the UI as an optional peer of Vitest 4.1.5 without a resolved installation. Add the matching dev dependency if the UI is supported, or retire that script. Validate via a clean locked installation.

The local top-level dependency inventory also reported `@tauri-apps/plugin-opener@2.5.4` as extraneous. It is absent from the current manifest and locked installation graph. Treat this as local installation drift. The [desktop workflow](../.github/workflows/validate-desktop.yml) pins Node and Rust and uses a locked npm install on Windows and Ubuntu. It is manual-only. Consider a smaller automatic pull-request gate for the offline checks, leaving the full packaging matrix available separately.

This review covered installed packages, lockfiles, build behavior and workflow configuration. It did not assess registry advisories, determine the latest upstream releases, refresh dependencies, run hosted CI or repeat a clean installation. See the [release readiness audit](release-readiness-audit.md) for earlier packaging evidence.

## 10. End-to-end novel-writing rehearsal

The synthetic manuscript started at 15,336 words across 12 chapters. Eleven chapters used repeated prose for scale. The first chapter had two deliberately constructed scenes. This exercises a multi-chapter workflow with controlled evidence. The 200,000-word typing fixtures separately exercise size.

| Stage | Surface | Evidence |
| --- | --- | --- |
| Create and populate | Native project and chapter commands | Twelve chapters, a repeated ferry name, one withheld fact and a private marker in the last chapter |
| Research | Desktop search and editor | Exact lookup returned two matches across 12 sources. Opening the West Pier result selected precisely “Cormorant” in chapter eight. |
| Diagnose and plan a correction | Desktop Assistant, Continuity and editorial queue | Both source passages highlighted. The author explicitly created one task. A later false candidate was cancelled. |
| Revise and save | Desktop editor and native revision reader | Saving the first edit increased history from one to two entries. The corrected version brought it to three. The prior audit became stale. |
| Compile | Native review and publish commands | A stale two-chapter proof was refused. A new 1,469-word Markdown edition contained the saved addition and chapter-eight passage, excluding the last-chapter marker and task title. |
| Plan and maintain the world | Native versioned commands | A stale plan and a stale category guard were refused. A subsequent reading preview excluded the private planning marker. |
| Back up and restore | Native commands and restored project readers | Chapter-by-chapter equality, readable editorial and planning records, world summary preserved, altered backup refused |

This combined UI actions with registered desktop commands for setup, publication, planning, worldbuilding and restore. It did not automate every native picker, install or upgrade the application, test Linux, export every format, or evaluate a full-length original novel with a human editor. Live inference covered one short chapter on one local model. No author project was used.

## Recommended sequence before 014

1. **Protect author input.** Repair the composer lifetime and lock in cross-project isolation. Include the inexpensive Home refresh ordering fix.
2. **Protect editorial judgment.** Separate verified passages from inferred conflicts, repeat the positive and negative controls and keep unsupported edits disabled.
3. **Make AI approval consistent.** Share rendered budget calculations, clarify model readiness and compare the same request before and after approval.
4. **Reduce maintenance risk incrementally.** Consolidate command ownership, remove confirmed leftovers in small groups, type the touched UI boundaries and repair the optional test script. Keep broader cleanup and launch profiling independent of feature delivery.

Start 014 once the three P1 findings have passing regressions, the combined author workflow still succeeds and the full gate remains green. Do not require deleting every candidate module or rewriting the shell to begin the next feature.
