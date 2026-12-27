# Author Workflow Guide

You can write, search, review world facts, restore history and export a project offline. Assistant requests and continuity audits use a model profile you choose.

## Project Workflow

1. Create or open a StoryWriter project folder.
2. Create stories and chapters from the sidebar or menu actions.
3. Open documents in tabs.
4. Edit story manuscripts or world entries directly as formatted Markdown documents.
5. Save individual documents or use save-all.
6. Close a project or quit only after resolving dirty-document prompts.

When you switch projects, StoryWriter asks about unsaved work, including background tabs. **Cancel** keeps the current project open. A failed replacement leaves the current workspace available. If a tab is unavailable, restore the missing file or resolve the access problem and use **Retry**.

## Saving and recovering work

Choose **Settings → General → Autosave**. **After delay** saves after one idle second. **On focus change** saves when you leave the editor. **Off** and **Manual** both require an explicit save. All modes keep private crash recovery active.

**Draft protected** means the current edit has a private copy on this device. **Saved** means the project has acknowledged the write. A sudden exit can still lose typing since the last successful checkpoint. If a checkpoint fails, use the retry control or save immediately. **Save all** checkpoints dirty tabs before writing them in order. If a write fails, review the per-tab results and retry unsaved documents.

After an interruption, compare the saved text with the private draft. Check the original folder, especially after moving a project or opening a restored backup. **Restore draft** opens the text for review. Save deliberately or continue editing to resume normal autosave. **Review later** keeps the copy available. **Save separate copy…** writes the draft body to a new Markdown file. **Discard recovery copy** removes that private copy.

When another program changes a file, **Compare with disk** shows the external version beside your draft. To keep both, save a separate copy first. **Discard edits and reload** replaces the open draft with the reviewed disk text. If you need to merge, open the copy separately and bring the wanted passages into the current version.

## Deletion, history and independent copies

Save or explicitly discard edits before deleting their owner. Use **Story → Restore deleted work…** to recover a saved chapter, story or world entry. Restore the parent story before a separately removed chapter. Resolve any occupied destination first. Deletion retains a project-local copy and is unsuitable for permanently erasing sensitive material.

In history, a manuscript revision restores text through a reviewable diff and keeps the current title. Older unverified snapshots deserve extra scrutiny. If the history index is damaged, inspect the reported lines and choose **Preserve original and repair history** to retain the old index and keep usable records available. If an interrupted save blocks opening, **Create rescue copy** preserves files separately for inspection. It cannot reconstruct independently damaged files.

Save all wanted changes before **File → Back up or restore…**. Pick an independent location you trust. To recover without the original project, use **File → Restore project backup…** on Home. Choose a new folder and open it after verification. See [what a backup includes](project-format.md#independent-local-backups). Backups are manual and readable by anyone with access to the folder.

## Privacy and preferences

Application preferences apply across projects. Wait for the save acknowledgement before relying on a change. If a write fails, retry or discard the pending change. **Settings → Privacy → Local-only mode** blocks new model requests and connection checks, including local servers. It does not withdraw requests already sent. An unreadable privacy setting blocks new requests until it can be validated.

## Manuscript Editing

The editor defaults to formatted Markdown mode. Markdown syntax remains the storage format, but the editor should behave like a writing surface instead of exposing raw syntax during normal editing.

Use the formatting toolbar for headings, emphasis, lists, links, code, quotes, scene breaks, and Markdown/source mode when needed.

## Find evidence

Press **Ctrl+Shift+F** on Windows or Linux, or **⌘⇧F** on macOS. Type a phrase to find every occurrence, including repeated matches within a chapter. Use the story, category, status and content filters to narrow results. The story name distinguishes identically titled chapters. **Next page** and **Previous page** move through matches. An incomplete search lists sources the app could not read.

Use Tab and Enter to open a match. Text results select the original words. A fact or event opens its record. If an edit leaves several possible matches, refresh the search and choose again. Open drafts take precedence, even when you have cleared all the text. After an external edit, use **Refresh search**. Resolve an open draft before expecting the saved version to appear.

Search uses the actual words in the project. Try an alternate spelling or alias when a paraphrase returns no results. No model or embedding service is involved.

## Worldbuilding

Worldbuilding entries are editable documents. Use prose notes to describe characters, locations, factions, rules, chronology, and constraints.

When characters share a name, use **Unresolved mentions** in the context panel to choose the intended entry. Save the document first. An edited quotation or deleted entry may require a new choice. **Hide suggestion** affects that document's suggestions. To keep a source out of a model request, use **Exclude** in the request preview.

For an optional structured claim, open a world entry and its context panel. Under **World facts**, enter the predicate, value and named source, then choose **Propose fact**. You can attach the last manuscript quote you opened from a result. Check the source before accepting or rejecting the proposal. A changed source needs fresh review. Save or resolve pending edits before deciding.

**Author research** lets you inspect the timeline, including proposals and conflicting records. For a flashback choose **Scene-aware**, enter a whole year and apply the scene. Validity includes both endpoints. Unknown dates, future or expired records and conflicting claims do not count as established scene facts. A viewpoint does not establish what the character knows. Free-form notes and chapters can still contain later events. Exclude those sources if you need to avoid spoilers.

Open history to inspect an earlier world entry. **Restore complete entry** restores the notes, metadata and facts together. Older revisions offer **Restore notes only** and retain the current metadata and facts. Resolve unsaved changes or a disk conflict before restoring.

## Assistant

The Assistant panel can answer questions, request additional documents, and stage edits for review.

- Selected/focused edits use app-owned ranges.
- Broad drafting edits may stage a full-document Markdown replacement.
- The model selector chooses the profile for the current request.
- All AI text changes must be reviewed through inline diff before acceptance.

Each preview starts with **Current document only**. Choose **Current story**, **Current and selected documents** or **Entire project** to grant broader access. A world note and its facts can be selected separately. Excluding the parent entry also excludes its facts. Check the destination, source names, excerpts, omissions and limits. Following a source from the preview cancels the pending request. Prepare a new preview when ready.

A pin requires a complete source within scope. Resolve a missing, excluded, blank or oversized pin before sending. For optional sources, the app can use a shorter relevant passage. Model follow-ups stay within the approved evidence. Previous messages are available only in whole-project research without exclusions. Approving a request does not accept its edits.

## Continuity

Continuity audits inspect the active manuscript against requested worldbuilding context. Findings should be actionable and grouped by severity.

Audit suggestions are reviewable edits, not automatic rewrites.

Use **Run audit** in the Continuity panel to highlight the passages behind a finding.
Use the numbered **Open source** buttons to inspect each passage, including supporting
chapters or world records. Unverified or disputed findings remain available for
review. They cannot authorize an edit or a decision. Rerun the audit after changing
the draft, a supporting source or the approved interpretation. Earlier decisions
with ambiguous owners remain visible separately and do not hide current warnings.

When the whole manuscript fits, StoryWriter can use spare context to show the
model pairs of similar passages from different scenes. This helps it spot
changes in recurring details even when they have no worldbuilding entry.
When auditing by section, StoryWriter compares each scene with short excerpts
from earlier scenes and the worldbuilding you included.
Both whole and section audits may request more evidence. A repeated, unavailable,
out-of-scope or oversized request can leave a coverage gap. Inspect the coverage
notice and any individual findings before relying on the review. A completed
review can still miss contradictions.

If the model flags two conflicting worldbuilding records, look for a **Warning**
without a proposed edit. StoryWriter checks the quoted values against the loaded
records and the highlighted passage. When it can identify a match, the warning
names the record the draft follows and the one that differs. Review both records
and decide which is authoritative before changing the draft.

## Import And Export

Import and export belong under File workflows, not settings. Export writes selected manuscript and world-entry content to a chosen folder. Import accepts clean Markdown or text files and creates editable project items.
