# Author Workflow Guide

This guide summarizes the expected 0.1 writing workflows.

## Project Workflow

1. Create or open a StoryWriter project folder.
2. Create stories and chapters from the sidebar or menu actions.
3. Open documents in tabs.
4. Edit story manuscripts or world entries directly as formatted Markdown documents.
5. Save individual documents or use save-all.
6. Close a project or quit only after resolving dirty-document prompts.

Recent-project cards and continue-writing flows should always point to real local project data.

## Manuscript Editing

The editor defaults to formatted Markdown mode. Markdown syntax remains the storage format, but the editor should behave like a writing surface instead of exposing raw syntax during normal editing.

Use the formatting toolbar for headings, emphasis, lists, links, code, quotes, scene breaks, and Markdown/source mode when needed.

## Worldbuilding

Worldbuilding entries are editable documents. Use prose notes to describe characters, locations, factions, rules, chronology, and constraints.

The AI/context system should infer useful details from those documents over time. Authors should not have to maintain separate fact forms for normal writing.

## Assistant

The Assistant panel can answer questions, request additional documents, and stage edits for review.

- Selected/focused edits use app-owned ranges.
- Broad drafting edits may stage a full-document Markdown replacement.
- The model selector chooses the profile for the current request.
- All AI text changes must be reviewed through inline diff before acceptance.

Pinned documents are always sent as context candidates. The model may request additional documents from the project catalog when it needs more context.

## Continuity

Continuity audits inspect the active manuscript against requested worldbuilding context. Findings should be actionable and grouped by severity.

Audit suggestions are reviewable edits, not automatic rewrites.

Use **Run audit** in the Continuity panel to highlight the passages behind a finding.
When two passages conflict, use the numbered buttons to jump between them. An exact
quote must identify a unique passage in the audited draft. If the app cannot verify
a location, the finding stays in the panel without a highlight. After editing the
draft, run the audit again to refresh the highlights.

When the whole manuscript fits, StoryWriter can use spare context to show the
model pairs of similar passages from different scenes. This helps it spot
changes in recurring details even when they have no worldbuilding entry.
When auditing by section, StoryWriter compares each scene with short excerpts
from earlier scenes and the worldbuilding you included.
The audit can recheck a section once when a completed reply is incomplete or
doesn't identify a unique passage. Check the coverage notice for any remaining
gaps. A completed review can still miss contradictions.

If the model flags two conflicting worldbuilding records, look for a **Warning**
without a proposed edit. StoryWriter checks the quoted values against the loaded
records and the highlighted passage. When it can identify a match, the warning
names the record the draft follows and the one that differs. Review both records
and decide which is authoritative before changing the draft.

## Import And Export

Import and export belong under File workflows, not settings. Export writes selected manuscript and world-entry content to a chosen folder. Import accepts clean Markdown or text files and creates editable project items.
