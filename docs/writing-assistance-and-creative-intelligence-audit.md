# Writing assistance and creative intelligence audit

The baseline at `dce203f` was tested through the desktop bridge, editor and local model. The initial audit covered 13 synthetic live requests. These findings explain the changes to the [author workflow](author-workflows.md#assistant) and the [project file format](project-format.md#writing-guides).

| Finding | Change and verification |
| --- | --- |
| A control beside one proposal decided every change. | The reviewer groups touching ranges and shared evidence, applies one independent decision, then checks the remaining ranges against the new draft. Browser tests cover accepting and rejecting the first change and undoing it. |
| Ask could retain deleted words or share more than a selection. | A typed attachment identifies the project, tab generation and exact range. Native preparation rechecks it. Editing the passage blocks the original request until the author reselects or detaches. The browser regression changes the selected words before sending. |
| Fluent prose could repeat the next action. | The joined preview compares new wording with unchanged text on both sides. A short exact following sentence can be removed from the proposal with a separate preview. Only the author can keep flagged text or approve a correction. |
| The cursor command stopped at a notice. | Continue uses a zero-width insertion, explicit excerpt and maximum word count. The editor checks the live caret and original draft. Browser cases cover blank, middle and final positions, rejection, acceptance, undo, moving the caret and a repeated sentence. |
| Visible chat did not show the model’s actual history. | Approval lists eligible turns after filtering. Budget pressure can drop earlier turns. An explicit excerpt replaces automatic history. Provisional ideas, incomplete replies and passage-specific advice stay out of automatic reuse. |
| Advice and invention could be mistaken for edit instructions. | Ask and Explore prevent staging. Revise retains review. Explore can return two to four alternatives with trade-offs, with plain prose as a fallback. |
| Style and voice direction lacked a consistent author-controlled source. | Versioned local guides, saved example references and one-request briefs feed the approval screen. Tests cover conflicting saves, stale or excluded sources, and backup restoration. |
| A story-wide craft judgment had no reliable coverage information. | Local chapter scans show progress, omissions and evidence. Tests cover 200,000 words, dirty and inaccessible sources, cancellation, resumption, stale evidence and restoring dismissed observations. |

## What live testing established

The isolated desktop used synthetic drafts and a local Gemma 4 12B profile through llama.cpp. A guide was saved, explicitly attached, reviewed and used to open a blank chapter. The suggestion could be accepted, undone, redone, saved and reopened. A later preview omitted the unchecked guide. A custom atmosphere revision could be rejected unchanged. A repeated phrase found in an unsaved draft was sent as a passage-only question. The reply staged no edits. A plot exploration produced three ideas. After dismissing one and explicitly reusing another, the next approval showed just that idea and excluded history.

Gemma sometimes omitted the separator after a sentence or echoed the next sentence even after one retry. The final run preserved a clear sentence boundary and the repeat remained visible for review. The author-selected correction removed the echoed sentence, kept the model’s line break and left the existing prose intact. Undo restored the original. Unshared prose never prompts a retry. Similarity checks are lexical and can miss paraphrases.

## Interpretation

Checks cover source boundaries, edit decisions and recoverability. They cannot establish literary quality, originality or continuity. A later word match can be unrelated to an apparent setup. An author may deliberately repeat an action, vary a voice or leave a promise unresolved. See [functional limits](functional-limitations.md) for scan and disclosure limits.

## Validation record

The full local suite passed. Lint and the production build passed, with the existing bundle-size warning. The frontend ran 703 tests across 192 files. The full native run passed 680 tests with six opt-in probes ignored. The harness passed 345 tests across 36 targets plus 12 script tests. The performance subset passed 36 tests with one opt-in probe ignored. The smoke run passed 64 browser cases across desktop and compact layouts. All 36 skipped cases belong to the separate editor benchmark matrix. Suite totals overlap.

The production browser benchmark used 200,000 words, dense matches, CRLF, 500 entries and 300 keys per run. With other checks running, two-frame p95 ranged from 32.0 to 70.9 ms. A second set with those checks idle measured 30.5, 29.9 and 28.3 ms, within the 100 ms target. In that second set no first frame exceeded 100 ms. Three gaps between frames exceeded 100 ms. The largest two-frame sample was 510.8 ms, with a 23 ms first frame and a 487.8 ms gap. The two slowest runs each had a simulated checkpoint start during their worst sample and no overlapping long task in the trace. The bridge cannot measure disk latency or establish causality. As in the [earlier timing investigation](batch-7-functional-audit.md), occasional long frame gaps warrant further profiling. The separate craft index test covered 200,000 words. The typing benchmark did not run a concurrent craft scan.
