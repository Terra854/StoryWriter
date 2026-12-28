# Editor reliability and data protection audit

Reviewed StoryWriter at `08660d8` on 2026-12-27. The original findings and line references from “Decision” onward describe that revision. The follow-up below covers the subsequent working tree.

## Implementation and verification follow-up

### Reviewed manuscript conflict merges

**Compare with disk** can offer a **Merged preview** for an unlinked manuscript when the author and another editor changed separate line ranges against one saved version. The comparison preserves whitespace, Unicode and original line endings. Each side contributes one contiguous span, so multiple local edits around a disk change can require manual reconciliation. Repeated lines with ambiguous boundaries, overlapping edits, title changes, world entries, linked text and missing versions keep the comparison and separate-copy workflow.

**Open merged draft** rechecks the project identity, story and chapter, current tab, disk version and reviewed text. The editor starts a fresh undo history with the merged draft still dirty. The next save checks against the reviewed external version. Recovery protects the merged generation separately. The [merge tests](../src/features/editor/conflict-merge.test.ts) cover line boundaries and exclusions. [Application tests](../src/App.test.tsx) exercise guarded save, stale previews and project replacement.

### Original release checks

The five blocker scenarios were repeated on Windows with a rebuilt Tauri debug executable and production frontend assets. The desktop tests used isolated WebView and application storage, synthetic projects and no live model. Updated instructions are in [Author workflows](author-workflows.md) and [Project format](project-format.md).

| Original risk | Observed result after implementation |
| --- | --- |
| Crash before first save | After a private acknowledgement in Manual mode, forced termination and restart offered the exact text for comparison. Restore left the saved file alone. Explicit save preserved CRLF and trailing spaces. A second crash in Off mode recovered deliberately empty world notes. |
| Open recent | Switching from a dirty chapter to a project with the same starter IDs prompted for a decision. Cancel retained the original project and local text. |
| External edit followed by rename | The rename refused the stale version. Save preserved the external body. Comparing and explicitly reloading displayed that body and a clean save state. |
| Creation over an unclaimed file | Both chapter and world creation chose fresh IDs. The original standalone Markdown files retained their exact bytes. |
| Metadata locked during deletion | Windows denied deletion. Both original files still existed with their latest text after reopening. Automated fault injection also exercised interrupted delete, restore, collisions and retry. |

Six spaced keystrokes produced zero timestamp changes on the workspace and manifest. Idle autosave wrote the project. Focus mode left the file unchanged while typing and saved when focus moved to Settings. A three-tab Save All saved the first item, protected the conflicting and skipped drafts, and retained the externally edited file. A denied preference write displayed its failure and retained the previous mode until retry succeeded. The desktop commands also created a verified external backup and restored its saved text into a new directory.

The offline regression suite checks draft generations, continuous typing, undo to the saved baseline, history repair and digest verification, older snapshots, unavailable tabs, blocked model requests, restored links and decisions, and rejection of altered backups. Forty automatic saves of a 64 KiB chapter produced at most two automatic milestones. Manual, accepted AI and restore changes still received their own history records.

Windows intermittently denied replacement just after a new file was created. A no-replace move for new files passed 161 successive runs of the affected world-entry test pair. Bounded replacement retries check for intervening edits and stop on divergence. A separate Windows repetition covered 168 deletion and restoration cases without failure.

| Validation | Result |
| --- | --- |
| Frontend unit and integration | 452 passed in 166 files |
| Rust core | 519 passed, one manual vault check ignored |
| Offline harness | 339 passed across 36 targets |
| Performance | 35 passed |
| Browser smoke | 24 passed across desktop and compact Chromium |
| ESLint, TypeScript, production frontend build, native debug build | Passed. Vite flagged a large bundle. |

The Rust selections overlap. The native vault check is opt-in and was not run. This verification did not simulate physical power loss or certify other platforms or filesystems. Private drafts and independent backups contain readable writing. Checkpointing can lose changes made since the last acknowledgement. Backups are author-triggered. Preserve a separate copy for device failure.

## Decision

Prioritize preventing loss of the author's latest words. Five reproducible failures can discard drafts, replace externally edited prose or leave a chapter half deleted. Fix these before connecting the one-second autosave timer to the current save pipeline. That pipeline can accept a stale body after rename, and each changed save creates a full historical copy.

For authors using this build, save manually and check for conflicts before switching projects. Keep a separate copy of the closed project folder before reorganizing files. Export covers selected writing. It does not reproduce a complete project with history. The Backup & Sync and Local-only controls should not be relied on for protection.

## Evidence and limits

I exercised the Windows debug desktop with a separate app-data directory, WebView profile and temporary projects. **Desktop** means an interaction in the real WebView with native persistence. **Command** means a direct call to the registered Tauri command with filesystem inspection. **Review** means a source finding. All edits, file damage, locks, abrupt terminations and moves were confined to disposable instances and fixtures.

The focused baseline ran 103 frontend tests in 36 files and 78 Rust tests in 23 previously built test executables. All passed. This was not a fresh Rust build or a full release gate. The fault exercises below were separate manual probes. No model calls, external providers or real manuscripts were used. I did not test physical power loss, full disks, network filesystems, macOS, Linux or simultaneous application processes writing the same project.

## Protections worth keeping

- [Editor](../src/shared/components/ManuscriptEditor.tsx#L188) and [tabs](../src/features/editor/multiple-document-tabs.store.ts#L78) track text, title, undo state and edit generations. Undo and redo worked in the desktop probe. The 64-entry editor history cache is in memory and checks document text before reuse.
- [Save coordination](../src/App.tsx#L813) serializes saves per project path and tab. [Normal close](../src/App.tsx#L1792) tracks decisions by generation and intercepts native window close. Preserve these checks for edits arriving during a save or close.
- [Guarded manuscript writes](../src-tauri/src/services/project_store/project_lifecycle.rs#L510) validate identity, body path and the expected version of metadata plus prose. [The transaction](../src-tauri/src/services/project_store/atomic_write.rs#L88) locks the project, stages old and new bytes, writes a journal and replaces files via synced temporary siblings. A simulated pending write replayed on open and cleared its journal. With a third version on disk, open refused to overwrite it and retained the journal. That safe stop still needs a recovery workflow.
- An ordinary external edit followed by Ctrl+S produced a conflict, kept both versions and wrote a private draft. [World revision restore](../src-tauri/src/services/revisions/revision_history.rs#L229) checks the reviewed disk version. Complete world snapshots also bind the notes to their metadata and facts. Manuscript previews enter the [review flow](../src/features/revisions/revision-history.tsx#L124) before changing editor text.

## Five release blockers

### 1. A draft can disappear before its first save

**Desktop.** With the default **After delay (1s)**, I typed a unique marker into a saved chapter, waited 3.2 seconds and saw Unsaved Changes. Neither the manuscript nor the recovery directory contained the marker. After abruptly stopping that instance and reopening through Continue writing, only the previous text remained. A world entry also had no durable edit after 2.1 seconds. Manual save persisted it.

I selected **On focus change**, verified the native setting, typed, moved focus into Settings and waited 1.6 seconds. No save or recovery copy appeared. After a separate save conflict, further typing also failed to update the recovery copy after 1.6 seconds.

[The selector](../src/app/storywriter-ui/settings.tsx#L31) stores a preference. [Typing](../src/App.tsx#L738) updates memory. [Recovery writes](../src/App.tsx#L895) occur after save attempts. A crash before an attempt bypasses both protections.

**Required outcome.** Checkpoint dirty drafts independently of canonical saves, including empty text, title changes, world notes and accepted edits. Bound the interval even during continuous typing. Track the exact generation on disk. Show checkpoint failure separately from save failure. Define what Off and Manual mean and explain any private recovery copy.

### 2. Open recent bypasses dirty-close protection

**Desktop.** I edited project A, chose File → Open recent → B and immediately landed in B. There was no save, discard or cancel prompt. A's saved text was unchanged and the edit existed in neither project nor the recovery directory. Both projects used the same initial story and chapter IDs.

[Open and create](../src/App.tsx#L678) load replacement tabs outside the close workflow. The ordinary folder picker shares the open function. Only Open recent was exercised end to end.

**Required outcome.** Route every project replacement, including reopening the current path, through the same decision process as close. Keep the old workspace intact until the replacement loads successfully. Reject late results belonging to the previous project. Test cancellation, failed load, drafts in background tabs and edits during transition.

### 3. Rename can authorize a stale overwrite

**Desktop.** I typed in an open chapter, changed its Markdown externally, chose Story → Rename chapter and pressed Ctrl+S. The UI reported Saved. The older editor text replaced the external version without warning. The external body survived in a revision, which limits the damage if the author notices.

[Rename](../src-tauri/src/services/document_store/chapter_organization.rs#L18) rereads the active document. [The caller](../src/App.tsx#L1138) and [tab update](../src/features/editor/multiple-document-tabs.store.ts#L117) adopt its new version while retaining an older editor body. A related **command** probe reordered chapters and then saved against the original version. Reorder had rewritten metadata and the save falsely conflicted. [The UI](../src/App.tsx#L1188) only refreshes the workspace there.

**Required outcome.** Check the previous version before structural changes. Advance the tab's baseline only after verifying which bytes changed. Preserve unrelated dirty text. Test active and background tabs, identical chapter IDs in different stories, and real external edits before and during rename or reorder.

### 4. Creation can truncate existing Markdown

**Command.** I placed prose in `orphan.md` without its JSON metadata and created a chapter named Orphan. The command succeeded and the file became empty. Creating a world entry over an existing `entry_harbor.md` without its JSON file produced the same result.

[Chapter allocation](../src-tauri/src/services/document_store/create_chapters.rs#L67) checks the JSON filename. [World allocation](../src-tauri/src/services/world_store/create_world_entries.rs#L27) checks known entries and retired IDs. Neither reserves every prospective source file before creating an empty body.

**Required outcome.** Create new paths exclusively. Detect partial sets of files and offer repair or a different name. Never truncate an unclaimed body, metadata file or fact file. Exercise imports too, since [import](../src-tauri/src/services/import_export/project_content.rs#L269) separates creation from populating text.

### 5. A failed delete can already have erased the latest text

**Command.** I held a Windows handle on a chapter's metadata permitting read and write but denying deletion. Delete returned sharing violation 32. The JSON remained, the Markdown was gone and the latest saved words were absent from project and recovery files. The preceding save had archived the previous body.

[Chapter delete](../src-tauri/src/services/document_store/delete_documents.rs#L33) removes the body first. [Story delete](../src-tauri/src/services/document_store/delete_stories.rs#L30) recursively removes a directory. [World delete](../src-tauri/src/services/world_store/delete_world_entries.rs#L35) retires the ID, then removes several files separately. The latter two risks come from review. A confirmation dialog cannot recover a partial operation.

**Required outcome.** Preserve a complete, restorable copy before removal. Journal the operation and its manifest, identity and workspace changes. Support undo or restore, including name collisions. Inject an error at each step and restart. The original or a complete recoverable copy must survive every failure.

## Additional findings

### High priority — recovery and save coordination

- **Wrong project can receive a draft.** In a command test, moving a project made its recovery lookup return nothing. Creating another project at the old path with a different project UUID returned the original draft. [Recovery storage](../src-tauri/src/services/document_store/draft_recovery.rs#L19) keys plaintext records by path and tab ID. [The prompt](../src/App.tsx#L443) still requires approval. No automatic cross-project write was observed. Bind records to stable project and document identities, handle moved and cloned projects explicitly, and quarantine ambiguous legacy copies.
- **Reused chapter IDs inherit history.** I saved a second chapter twice, deleted it and created a chapter of the same name. The replacement received the same slug and both previous revision IDs. Retire manuscript identities as world entries already do. Check references, drafts and history when recreating a story too.
- **Recovery has no clear lifecycle.** Review found that Keep saved version leaves the copy, a checked tab is skipped on later lookups, and [discard](../src/App.tsx#L1936) starts clearing without waiting. Offer compare, recover as a separate copy, defer and explicit discard. A failed read must be retryable. Guard cleanup against newer generations, and make private storage location, age and removal visible.
- **Save All can leave later tabs unprotected.** In a three-tab desktop run, the first saved, the second hit an external conflict and received a recovery file, and the third stayed dirty with no durable edit. [The loop](../src/App.tsx#L964) stops at the first failure. Checkpoint all pending drafts first. Report saved, conflicted, failed and unattempted tabs with a retry action.
- **Some native writes bypass the reviewed version.** The registered [legacy save](../src-tauri/src/cmd/project.rs#L132) accepted an older body over an external change. [Direct manuscript restore](../src-tauri/src/services/revisions/revision_history.rs#L178) accepted a deliberately stale version when the current text matched, restored the old prose and retained the new title. Its content comparison trims trailing whitespace. These are command findings. The normal editor uses guarded writes and [accepts a manuscript diff](../src/app/StoryWriterUI.tsx#L7313). Retire unused write commands or require the same exact precondition throughout. Make the scope of text-only restore explicit.

### High priority — revision integrity and project access

- **One broken history row hides good revisions.** I appended a partial JSON object to `revisions/manifest.jsonl`. Listing failed with a line number. The next guarded save succeeded and appended a valid record, but listing still failed. [Loading](../src-tauri/src/services/revisions/revision_history.rs#L283) parses the whole project log before filtering. Preserve the damaged original, identify unreadable rows, expose verified records and offer non-destructive repair.
- **A damaged manuscript snapshot appeared as valid prose.** Changing one byte without changing length changed the preview without a warning. Add integrity metadata for new snapshots, recheck it at restore and distinguish older unverified records. Use the existing world companion check as a model. Keep reviewed restore reversible.
- **Session damage can block access to healthy writing.** Malformed `workspace-state.json` allowed the native project open and direct chapter read, then failed the workspace summary. In a separate desktop run I temporarily removed the body of the second of two open tabs. Reopening silently persisted just the first tab. [Tab restoration](../src/App.tsx#L352) drops failed reads, and [workspace loading](../src-tauri/src/services/project_store/project_lifecycle.rs#L146) depends on session JSON. Offer a safe open, preserve the damaged state, list unavailable tabs and retry before replacing the saved session. Treat a conflicting save journal separately and provide a read-only comparison or rescue copy.
- **Write guarantees vary across the project.** Review found direct writes in [chapter organization](../src-tauri/src/services/document_store/chapter_organization.rs#L100), [story metadata](../src-tauri/src/services/document_store/story_metadata.rs#L79) and [recents](../src-tauri/src/services/project_store/recent_projects.rs#L154). A lock alone does not make a sequence of file changes recoverable. Extend coordinated writes to canonical multi-file operations and use atomic replacement for independent JSON files. Keep rebuildable state failures from blocking manuscript access.

### Storage cost and editor fidelity

| Observation | Recommended change |
| --- | --- |
| In the desktop editor, six characters typed about 220 ms apart produced six successive timestamp changes on **both** `workspace-state.json` and `storywriter.project.json`. The manuscript remained unchanged. | [The effect](../src/App.tsx#L512) depends on the whole tab array. [The native operation](../src-tauri/src/services/project_store/project_lifecycle.rs#L284) writes both files and rereads the workspace. Persist only changes to tab identity, order and selection. Serialize and coalesce session writes. |
| Forty changing saves of a 64 KiB body plus a counter produced 40 revisions totaling 2,573,052 bytes under `revisions/`, including a 17,080-byte index. The first prior body was empty. | [Each save](../src-tauri/src/services/revisions/revision_history.rs#L130) copies the full index into a new string and stages both versions. Separate short-lived draft checkpoints from historical milestones. Measure long-session growth and latency before making frequent canonical saves the default. |
| On Windows, editing and saving a CRLF chapter rewrote its existing separators as LF. A guarded save also dropped an unknown JSON field added to the chapter metadata before loading. | Define and test round-trip behavior for line endings, trailing whitespace, Unicode, deliberately empty documents and compatible extra fields. The extra field was synthetic. No loss of a recognized field was demonstrated. |

A journal, a private draft, undo, revision history and a backup serve different needs. All revision files live alongside the project. Losing that folder can remove the history with it. A usable local backup should be independently located, validated and restorable into a new directory. Preserve [project sources](project-format.md), history and reviewed decisions. Exclude rebuildable caches, private app settings, API keys and diagnostic captures. Clearly disclose any exclusions.

## Settings audit

The [settings schema](../src/app/storywriter-ui/settings.tsx#L25) declares 51 rows including actions and shortcut displays. The desktop reported 55 settings after loading native defaults. It counts merged keys, including four additional AI keys from [Rust defaults](../src-tauri/src/models/settings.rs#L80). Model profile management is a separate workflow. A key in storage is insufficient evidence that a feature runs.

| Group | What the code and probes show | Recommended treatment |
| --- | --- | --- |
| General | The autosave selector persisted, but neither tested trigger protected text. No runtime consumer was found for the delete confirmation, recent count, startup or update choices. Existing delete prompts are separate. | Implement and test save behavior first. Preserve destructive-action warnings until their scope is deliberate. |
| Appearance and editor | Theme, accent, density, UI scale, status bar and four prose settings have application paths. [Font mapping](../src/app/storywriter-ui/settings.tsx#L517) groups several choices into a few families. No corresponding preference wiring was found for minimap, line numbers, spellcheck, dictionary or smart punctuation. | Verify actual rendering and behavior after restart. Disable unavailable controls. |
| Backup & Sync | The UI defaults to local snapshots, five minutes and 90 days. No scheduler, retention job, Git auto-commit or cloud sync consumer was found. Save-time history exists independently. | Make available protection explicit. Start with verifiable local backup and restore. Keep Git and cloud integrations out of this work. |
| Privacy and canon | [Local-only](../src/app/storywriter-ui/settings.tsx#L405) promises to block outbound calls including AI. The key appears in defaults and settings UI, with no enforcement found in the request path. No outbound traffic was tested. No automatic audit-on-save preference consumer was found either. | Treat the privacy promise as urgent. Enforce it at the native boundary with an offline transport double or withdraw the guarantee. Do not silently start model calls on save. |
| Keyboard and advanced | [Change](../src/app/storywriter-ui/settings.tsx#L643) has no shortcut handler. The workspace action names `storywriter.json` and [returns immediately](../src/app/storywriter-ui/settings.tsx#L714). Project creation seeds `settings.json`. | Show shortcuts as read-only until implemented. Define app versus project scope and label the correct file. |

**Persistence failure, desktop.** I made the isolated app settings destination unwritable and changed focus-change to manual. The UI displayed manual without a persistence warning. Native access failed. After lifting the fault the durable value was still focus-change. A separate command submitted invalid values. Rust reset autosave and font size with warnings, but accepted a nonsensical retention choice and a string for the local-only boolean.

[The frontend](../src/features/settings/settings-management.api.ts#L41) falls back to browser storage on read failure, persists locally first and returns null on native write errors. [The modal](../src/app/storywriter-ui/settings.tsx#L484) does not await the result or display normalization warnings. [Workspace startup](../src/app/StoryWriterUI.tsx#L5828) reads the browser copy. The modal later loads native settings. [Native persistence](../src-tauri/src/services/settings.rs#L31) atomically replaces app settings and validates a subset of values.

Use one authoritative native settings snapshot at startup. Serialize updates, validate types and choices, apply acknowledged normalized values and surface errors with retry. Keep a corrupt original for repair. Distinguish cached or unsaved preferences from durable protection. An unavailable privacy preference must never silently broaden permission to send content.

## Recommended sequence and acceptance checks

1. **Contain loss immediately.** Add failing tests for the five blockers. Protect project transitions, prevent path collisions and stale overwrites, and make deletion recoverable. Remove misleading protection claims while the underlying features are unavailable.
2. **Protect drafts independently.** Introduce durable checkpoints with stable identities, monotonic generations and comparison on recovery. Cover blank text, world notes, title-only changes, edits during save, failed cleanup, move, clone and path reuse. Crash before first save and after a conflict. Recover the latest acknowledged draft without writing it over the saved file.
3. **Unify persistence and wire autosave.** Give every writer the same version checks, including structural edits and restore. Coalesce workspace updates. Use a fake clock for delayed, continuous and focus-triggered edits and verify manual modes. Simulate a conflict in the middle of Save All. Every submitted tab must have an explicit outcome and a durable copy of unsaved work.
4. **Make repair and restore routine.** Test interrupted publication before and after each file replacement, blocked renames, corrupt indexes, missing tabs and damaged snapshots. Restore a complete backup to a different folder, verify source bytes, links, revisions and decisions, then reopen offline with caches removed. Never prune the last good copy on failed backup.
5. **Make settings testable.** Verify each visible protection from UI change through native acknowledgement and restart to its actual effect. Include denied writes, invalid types, rapid edits, no-network mode and mismatched browser state. Run long typing sessions and confirm no per-keystroke workspace rewrites, bounded history growth and no stale save acknowledgements.

Preserve the current UI, local Markdown/JSON/JSONL authority, format `1.0.0` compatibility and explicit review of suggested text. Use optional backward-compatible metadata or plan a deliberate migration where identity changes require it. Keep automated fixtures synthetic and offline. A model is unnecessary for testing persistence of an already approved edit.
