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

## Import And Export

Import and export belong under File workflows, not settings. Export writes selected manuscript and world-entry content to a chosen folder. Import accepts clean Markdown or text files and creates editable project items.
