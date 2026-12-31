# StoryWriter workspace integration and writing experience

Baseline audit of main at `4364ef0`. All reproduction projects contained synthetic material. No live model, personal project, or application source change was required.

## Decision

Start with **correct input routing and unsaved work**. A writer can type a search into the manuscript, save it from a planning form, or lose a private draft while leaving the workspace. These risks outrank additional panels or visual customization. Preserve the present design and the existing manuscript recovery, evidence validation and reader privacy rules.

## Four release blockers

### 1. Find can edit the chapter

In a focused manuscript, press Ctrl+F or Ctrl+Shift+F and type immediately. At 800 and 1440 pixels both commands opened project search and left input in CodeMirror. In the native Windows app, Ctrl+Shift+F followed by typing “compass” left the search field empty. After the default idle save the chapter file contained “compass”. Undo and save restored the original prose in the disposable copy.

The handler at `src/app/StoryWriterUI.tsx:8444–8449` routes both actions to the same activity. The query input at `src/features/search/project-search.tsx:304–312` does not receive focus. Existing tests in `tests/e2e/story-memory.spec.ts:517–557` explicitly Tab to the field before typing, masking this failure.

**Require** chapter-scoped Find and project-scoped Search to put focus in the intended input on first and repeated invocation. Test rapid typing, an existing manuscript selection, a dirty chapter, focus mode and compact layout. Wait beyond autosave. Assert unchanged editor content, generation and on-disk text, no unintended save, and a sensible return to the previous caret on dismissal.

### 2. Planning shortcuts can write to the underlying manuscript

In the native app with Autosave set to Manual, edit a chapter, open Narrative planning, create a thread, type a title and press Ctrl+S. The chapter remained unchanged until the shortcut. It then saved, while the plan on disk stayed unchanged and the title remained in the form. In Chromium, Ctrl+. changed focus mode behind planning, Ctrl+K mounted a second dialog, and Ctrl+, added Settings. The unsaved planning form's own Close button correctly asked before discarding it.

The window key handler at `src/app/StoryWriterUI.tsx:8473–8521` runs in capture phase. It exempts some dialogs, including publishing and backup. Planning's bubbling key handler at `src/features/planning/index.tsx:187` runs too late. A native modal makes background controls inert but does not stop this window listener.

**Require** only the topmost active surface to handle shortcuts. Explicitly support or explain local Save. Block every unrelated write, project action or model operation. Test planning, review, Settings, palette, close prompts, recovery, assistant approvals, nested overlays and IME composition. Retain normal editing shortcuts inside text inputs.

### 3. Closing the native window loses unfinished planning work

With a clean manuscript, create a new thread and enter a title. An ordinary native window close exited without prompting. On reopen the saved plan matched the earlier copy and the draft was absent. This was a normal window close, not a forced process kill. The test confirms loss of an unsubmitted form, not loss of saved planning records.

`src/App.tsx:2441–2458,2571–2576` checks document tabs when quitting. The planning form has an independent local guard at `src/features/planning/index.tsx:83–114`. **Require** a shared leave decision for window close, quit and project changes, including in-flight writes. Preserve drafts on cancellation or failed save. Verify forms and manuscript tabs together so approving one decision cannot discard another.

### 4. Changing activities discards an editorial task draft

Native sequence — Editorial workspace → Tasks → New task → enter a title → Stories → Editorial workspace → Tasks. The form vanished with no prompt and no saved task. The conditional mount in `src/app/StoryWriterUI.tsx:8633–8642` destroys the local draft in `src/features/review/workbench.tsx:677–684`. Persisting the active document does not capture this state.

**Require** either retaining unfinished forms within their original project and story or asking before abandoning them. Cover sidebar toggles, workspace activities, focus mode, resizing, story changes, and app close. Test annotations, passes and feedback independently. Do not silently commit unfinished notes or carry them into another project.

## Ten-area assessment

| Area | Evidence and priority | Next check or improvement |
|---|---|---|
| 1. Layout and panel management | **High.** At the configured 800×600 native size the command button extended to x=827. In one state its entire 24 px box started beyond x=800. A 1440 → 800 → 1440 browser resize permanently hid Context. Split editor is disabled in the menu but its titlebar button is focusable and has no handler. | Separate intended layout from temporary responsive hiding. Use overflow actions and preserve access to recovery status. Test near 920 and 1180 px, long titles and dirty states. Disable or remove the inactive button until split editing is useful. |
| 2. Navigation and evidence | **High.** Opening the second scene selected its exact sentence and focused the editor. Reopening planning reset to Story overview. Search → Stories → Search cleared the query. Tasks retain a track/beat key but no route back to the originating beat was found. | Add a project-scoped return path with revalidation. Restore the originating panel, query, filters and selection where safe. Recheck story, document and version. Never jump by title alone or restore stale evidence as current. |
| 3. Editor responsiveness | **High investigation priority.** A roughly half-second delay occurred on both desktop and Chromium. The checkpoint overlap is not sufficient to attribute it to writes. | See measurements below. Preserve recovery deadlines. Trace frame scheduling, main-thread work, IPC and storage separately before changing the implementation. |
| 4. Commands and shortcuts | **Blocker.** See findings 1 and 2. In the palette, End put the active result at y=4596 below a list ending at y=508. Shift+Tab returned to CodeMirror behind the modal. Escape left focus on the document body. | Reuse the proven publishing focus boundary where appropriate. Scroll the active option into view, trap focus, restore the invoker and test the next typed character. Match menu, palette and keyboard availability. |
| 5. Distraction-free writing | **High.** Focus mode restored a simple compact Context layout, but Tab reached eight invisible activity buttons at opacity zero. The latest “Focus mode enabled” message could remain after exit. | Make hidden controls inert and expose a visible keyboard exit. Preserve selection, save status, stop and recovery actions. Test focus restoration after resizing and opening other tools. |
| 6. Drafting context | **Medium.** Manuscript Context has existing world, time and AI information. A modal planning workspace blocks simultaneous drafting. No corresponding active-scene beat list was found in the author context model. | Offer an optional compact read-only summary of linked beats, unresolved promises and tasks. Show saved versus draft state and uncertainty. Keep plans out of AI context, reader results, publication and canon by default. |
| 7. Feedback and errors | **High.** Recovery already has retry controls. Shell messages expire and some errors use generic three-second information notices. A focus-mode notification survived a reversal. No general history for failed shell operations was found. | Retain actionable failures until resolved or dismissed, coalesce outdated success messages and associate progress, retry and cancellation with the correct operation. Keep private diagnostics out of reader-facing views. |
| 8. Session restoration | **Blocker for unsaved forms, high for positions.** Native reopen restored the chapter but reset line 5, column 18 to line 1, column 1. The session serializes tab identities and active tab. Recent-project mode is populated as files. | Remember navigation and position separately from manuscript and private recovery. Fall back safely when a file changes, disappears or belongs to a copied project. Avoid persisting private search text by default. |
| 9. Accessibility and personalization | **High.** The Accessibility basics action reported six passes from hardcoded statuses. An automated offline scan found 11 contrast nodes and two nested-interactive nodes on the synthetic compact workspace. On native UI scale 100% → 130%, the root changed from 13 to 16.9 px but sampled menu, tab and Settings text stayed at 13 px and the select at 12 px. | Replace the misleading count with honest guidance or measured results. Separate nested controls, improve contrast, apply scaling consistently and test text clipping with keyboard and magnification. Leave manuscript typography independently configurable. |
| 10. Onboarding and discoverability | **Medium.** Home's enabled Keyboard shortcuts menu and Ctrl+/ did not open Settings. The workspace handler supports that destination. Bundled docs and other help entries are explicitly unavailable. | Route Home and workspace help consistently. Make a small offline guide to drafting, backups, planning and review reachable with no model or sample project. Audit enabled actions for real effects before adding a tour. |

## Important interaction with scene identity

In the native search reproduction the second scene contained 17 characters. Appending seven characters reduced overlap below the 75% threshold in `src-tauri/src/services/document_store/scene_records.rs:211–273`. The linked Departure record became detached. After undo and save the original prose was back, but the stored index remained null. The storyboard showed an unassigned written scene and a separate detached record. The original metadata was still present.

This is consistent with the intentional refusal to silently reacquire disputed scenes at lines 146–156. Keep that protection. Surface the affected references and offer an explicit, evidence-checked repair path. Verify undo across an intervening autosave, repeated passages, merges and duplicate titles. Do not infer ownership from matching prose alone.

## Timing evidence

The benchmark measures keydown to the first and second animation-frame callbacks, not physical display time. Each trial used five warm-up keys then 300 measured keys, at the end of a roughly 200,000-word CRLF manuscript. These are local observations, not universal speed guarantees.

| Environment | Trials | Two-frame p95 range | Slowest two-frame sample |
|---|---:|---:|---:|
| Profiled Chromium, production build, simulated bridge, dense matches, 500 entries, standard and editorial | 6 | 24.6–34.6 ms | 517.9 ms |
| Same browser setup, temporary copy with only the private idle timer changed from 450 to 950 ms | 6 | 24.2–33.2 ms | 516.4 ms |
| Windows Tauri debug host, production frontend, real local project, 800×600, manual saves, 2,000 scenes and no world entries | 3 | 22.8–23.8 ms | 519.2 ms |

- No measured first-frame callback exceeded 100 ms. In the desktop outlier the first callback took 18.6 ms and the following gap was 500.6 ms. The saved file contained all 915 typed characters including warm-ups. The desktop run used a different fixture and does not isolate the cost of entity matching. Desktop IPC timing was unavailable in the probe.
- In five of six original browser trials a long second-frame delay overlapped a checkpoint start. Sampled stacks frequently showed idle time. In the temporary comparison, two outliers of 503.2 and 485.8 ms occurred without a checkpoint start in the sample. The maximum protection deadline remained intact throughout. A checkpoint can be a consequence of an idle gap. These experiments neither prove a compositor problem nor exonerate all recovery work.
- Retain the 450 ms timer in the application. Next, compare a minimal editor and the full shell using the same fixture. Trace frame presentation, document visibility, task queues, input timestamps, recovery scheduling and write completion. Include foreground native release trials. Track long gaps separately from p95, validate saved bytes and never trade away crash protection to improve a benchmark.

## Source map for follow-up

Paths and line numbers refer to the audited commit.

- Layout and focus — `src/app/StoryWriterUI.tsx:519–558,7236–7354,8000–8055,8565–8601`, `src/app/theme.css:2677–2721,7132–7155`, `src/features/editor/responsive-workspace-panels.store.ts`, `src-tauri/tauri.conf.json`.
- Palette and Home — `src/app/StoryWriterUI.tsx:2526–2635,8451–8461,9573–9627`, `src/features/workspace/keyboard-shortcuts.store.ts`, `src/features/workspace/working-menu-bar.store.ts:16–39,359–364`.
- Cross-feature state — `src/app/use-evidence-navigation.ts:103–154`, `src/features/planning/index.tsx:30–40,115–167`, `src/features/context/context-panel-redesign.store.ts:163–206`, `src/features/search/project-search.tsx:54–90`, `src/app/StoryWriterUI.tsx:8686–8699,9192–9206`.
- Feedback and sessions — `src/app/StoryWriterUI.tsx:5915–5923,8308–8315`, `src/features/workspace/toasts-and-feedback.store.ts`, `src/features/editor/use-draft-protection.tsx:395–449`, `src/App.tsx:358–380,622–651`, `src-tauri/src/services/project_store/recent_projects.rs:150`.
- Accessibility and settings — `src/features/workspace/accessibility-basics.store.ts:10–52`, `src/app/StoryWriterUI.tsx:1334–1339,8451–8456`, `src/app/storywriter-ui/workspaceTheme.ts:110`, `src/app/storywriter-ui/settings.tsx:82–92`.
- Timing — `src/features/editor/autosave.ts:78–92`, `tests/e2e/story-memory.spec.ts:751–896`.

## Recommended implementation order

- **A — Safe commands and drafts.** Fix the four blockers, then verify cancel, retry, dirty forms alongside dirty tabs and no background writes. Add real key sequences that type immediately. Test window close through the native shell.
- **B — Navigation and recovery.** Restore the origin of a jump, expose broken links, support reviewed repair and preserve safe session positions. Verify that stale and cross-project targets never regain authority.
- **C — Responsive layout, focus and access.** Restore panel preferences after resize, keep controls reachable at 800×600, repair keyboard focus, contrast and scaling. Test compact, medium and wide layouts at 85%, 100% and 130%.
- **D — Measured responsiveness.** Start instrumentation alongside phase A. Ship performance changes only after reproducing the cause and checking recovery and data integrity.
- **E — Author context, feedback and help.** Connect saved plans to drafting, expose persistent actionable failures and fix unavailable or misleading controls. Keep optional conveniences such as split editing, typewriter mode and shortcut customization separate from acceptance of the safety fixes.

## Verification boundary

The existing focused Vitest run passed 94 tests in 26 files. Browser smoke passed 76 checks with 38 opt-in benchmark skips. Separate temporary probes exercised the cases above against a production frontend with a synthetic desktop bridge and against the Windows app. Eleven additional browser scenarios recorded observations, not assertions that the defects were fixed. The accessibility checks covered selected views and rules only. The findings are not a full accessibility certification. No macOS or Linux desktop checks, full release gate, model calls or packaging were part of this audit. The full module sets need regression tests during implementation.

These observations describe the original build. The isolated comparison did not change the shipped recovery interval.

## Follow-up

The [author guide](author-workflows.md#working-across-panels) covers the new controls. [Scheduling measurements](editor-scheduling.md) explain the frame gaps and the separate cost of parsing scene boundaries.

In a fresh Windows session the two Find commands captured the immediate query without changing saved bytes. In manual save mode the planning form prevented a manuscript save shortcut. A window close offered to retain the unsaved thread. A new task survived an activity change. The chapter reopened at line 5, column 17. Replaying the short-scene edit, save, undo and save produced a detached record as expected. Reviewing the unique original match restored its existing ID and scene date without altering prose. Navigating to its passage then reopening planning returned to the storyboard.
