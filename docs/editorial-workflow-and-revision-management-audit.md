# Editorial workflow audit

Investigated baseline 8c352e9 before design. The primary risk is losing the relationship between a review decision and the version it refers to. Keep author notes distinct from proof, and keep an editorial action separate from permission to edit.

## Findings and priorities

1. **Passage annotations — high.** The field anchors in `search/memory.rs` already carry project, story, chapter, version, raw UTF-16 range, quote and neighbors. The editor normalizes line endings for display. Two identical hits were initially current, both ambiguous after changing the context, both relocated to the same surviving phrase and both changed after deletion. A unique match cannot silently move a bookmark or prove which occurrence survived. Show a candidate, retain the original and require explicit reattachment. Preserve private annotations in an owner-checked sidecar with backups. Keep them out of model context, manuscript bytes and exports.
2. **Revision passes — high.** Scene plan notes and statuses describe one scene. They do not represent a developmental, line, copy or proofreading pass across scenes. Give each pass a story, purpose and lifecycle. Derive progress from linked work, show empty workloads and protect outstanding links on deletion.
3. **Tasks — high.** `continuity_issue_state.rs` stores a planned decision with a fallback note and dependencies. It has no independent task ID, due date, priority or pass. A decision hides the active warning. On rerun, the current decision key and dependencies must match. Unmatched nonlegacy state remains on disk and can disappear from the panel. Surface older plans separately, retain provenance and never infer missing evidence from the note.
4. **Review queue — high.** `continuity-audit.store.ts` filters open findings, craft decisions last only while the panel is mounted and AI proposals are bound to a live review target. Explicitly capture work from these sources with duplicate prevention. A task must never carry forward an old acceptance token. Closing a task must not declare a finding verified.
5. **Milestones — high.** `revision_history.rs` saves the previous state per target. A manual save followed by two rapid autosaves yielded two historical rows with 0 and 8 words while the current text contained 10. No combination of latest rows proves an atomic manuscript state. Capture ordered saved chapters under one project guard, with a name, identity and integrity checks. A manuscript milestone is narrower than an independent project backup.
6. **Comparison and restoration — high.** Revision previews bind one row to one owner. Structural history has a different purpose. Compare by chapter identity across ordering and title changes. Treat missing chapters as inspectable history. Stage one existing chapter’s prose only, revalidate before acceptance, retain title and structure and preserve undo and ordinary save checks.
7. **Editorial intelligence — medium.** The offline craft index has bounded evidence, omission counts and heuristic thread detection. The chat harness already separates advice from edits. Offer focused questions against explicit passages. Keep model participation optional. A passage cannot substantiate an entire character arc. Never send reviewer notes or other private metadata implicitly.
8. **Analytics — medium.** Attribution counts revision sources, including grouped autosaves. Snapshot word counts describe previous text. They do not establish daily words written or time spent. Compute current words, chapters, revision activity and pass progress separately. Read shared history once and label missing or damaged inputs. A concurrent editor benchmark should distinguish first-frame input from time between frames.
9. **Reader feedback — high.** A synthetic DOCX containing a comment, deletion and insertion produced only final visible prose in ordinary content review. It warned that comments were omitted and changes flattened. The saved manuscript stayed intact. Add a separate bounded reader-feedback preview. Preserve authorship, original quote and provenance. Leave uncertain associations unresolved. Recheck source and target, deduplicate and import only selected notes. Keep tracked-change merging outside this workflow.
10. **Publication readiness — medium.** `compiler.rs` verifies selected saved versions, conversion and format limits. A Markdown preview included a bracketed TODO without a warning. Add optional checks for placeholders, missing visible prose and outstanding work. Distinguish current drafts from selected saved chapters, report omissions and warn about scene subsets. Keep the exact compilation preview authoritative.

## Verification and sequencing

The audit used a disposable desktop project and direct Tauri calls for revisions, search anchors, import review and compilation. The planned-decision lifecycle was traced in code. Baseline checks passed 136 frontend tests and 105 Rust tests covering revision history, attribution, scene structure, import/export, continuity, counts and search. No private projects or model requests were used for this baseline.

Implement protected notes and tasks first. Link the queue and review passes to those records. Isolate milestone and feedback storage, then integrate comparison, advisory checks, keyboard navigation and validation. Keep project format 1.0.0. Exclude live collaboration, automatic manuscript merges, activity surveillance and autonomous editorial judgments.


## What changed after the audit

The [author workflow](author-workflows.md#review-a-manuscript) now connects annotations, passes, tasks and feedback to a shared notebook. The review queue distinguishes saved work from earlier plans. A named capture records the saved story independently of automatic revision history. Readiness counts disclose scope and omissions. See [project storage](project-format.md) and [remaining limits](functional-limitations.md).

### Desktop checks

- A synthetic chapter with mixed editing and CRLF text kept the selected highlight. A high-priority task was linked to a pass, completed and reopened. Restoring a backup to another folder retained the highlight, task, feedback, pass and named capture.
- Comparing with a saved milestone staged a single chapter replacement. Acceptance changed the editor, and undo returned the later draft. The saved file stayed unchanged during this check.
- A Word fixture with a classic comment and tracked edits produced a reviewable comment on an exact quote. A duplicate and an outdated preview could not add new work. The private comment did not appear in the compiled Markdown.
- The readiness panel found a placeholder and unfinished status. It showed two outstanding items and six historical snapshots for the fixture. History was kept distinct from draft word counts.
- Local Gemma 4 advice initially stopped mid-sentence. A shorter request produced a complete paragraph in the repeat check. A continuation exceeded a 20-word limit and was rejected. A new 90-word request succeeded. Saving that proposal as a task, rejecting the edit and reopening left the task available without edit authority. These examples verify review boundaries, not general model quality.

### Integrated validation

The offline full suite passed. A separate final frontend check passed lint, type checking, all 744 tests and the production build. The full native run passed 701 tests with six opt-in probes ignored. The offline harness passed 345 tests across 36 targets plus 12 script tests. Performance checks passed 36 tests with one ignored. The desktop and compact Chromium smoke run passed 72 scenarios and skipped 38 opt-in benchmark cases. These suites overlap.

The publication dialog reported four outstanding items for one saved chapter without exposing the private task body in the preview. Turning off placeholder checks removed the warning while leaving all five notebook items intact.

### Typing responsiveness

With the full suite finished, the production frontend ran three paired trials of 300 keystrokes per condition at the end of a 200,000-word CRLF chapter with dense links and 500 entries. The editorial condition started with a verified highlight in the open notebook. Two-frame p95 ranged from 27.9 to 28.9 ms with the notebook closed and from 22.8 to 24.1 ms with it open. These trials measure a synthetic browser bridge, not desktop storage performance. Panel layout differs between conditions.

The 100 ms p95 target does not rule out stalls. One first-frame delay and three subsequent frame gaps exceeded 100 ms across 1,800 samples. The worst two-frame times were 506 ms closed and 515 ms open. Both coincided with a simulated checkpoint start. This does not establish a cause. Keep the slowest frames visible in future comparisons.
