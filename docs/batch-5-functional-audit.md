# Batch 5 functional audit and verification

The checks used synthetic projects. The [author workflows](author-workflows.md) describe the controls and the [project format](project-format.md) explains compatibility.

## 5B · Continuity evidence

The original audit could mark a record conflict verified with a single manuscript quotation or just the text of a proposed replacement. Finding the proposed edit in the document establishes its location. It cannot establish the record's contents.

Direct and section audits now require a located target and independent evidence. For an internal contradiction, the second passage must be distinct and disjoint. For a record conflict, the second quotation must resolve to a supplied field with an unambiguous owner. Unsupported findings remain inspectable. A bounded citation retry can reuse supplied context without adding records or changing the proposed edit. Recheck the proof and versions before acting on the finding.

In the five original scripted cases, a lone passage, an empty evidence list, a record label alone and an unsent quotation all stayed review-only. The exact authorized record quotation enabled review of the proposed edit.

In the local Gemma 4 desktop check, a manuscript-versus-fact conflict highlighted the right sentence and cited the permitted fact. A separate unsaved two-scene contradiction highlighted both passages and targeted the second. Rejecting the suggestion preserved the draft. These checks establish source alignment. Authors still judge whether the statements truly conflict.

## 5A · Replacement boundaries

An edit ending immediately before punctuation could produce a doubled period. Other risks included missing word spaces and duplicated quotation marks. Review now joins each proposed replacement to its actual neighbors locally and checks again when accepting. In the live rewrite check, Gemma supplied the extra period. The local correction preview removed the duplicate without another inference request. Accepting and undoing restored the original wording. A heuristic warning can miss a problem or flag intentional typography.

## 5C · Story order

Whole-year filtering could admit a later event in the same year. Authors can now record positions within a year independently of narrative order. At a precise cutoff, ties qualify and missing positions in the cutoff year stay uncertain. Saved supporting chapters can contribute eligible scenes individually. Pins still require full eligibility. A mixed active target needs explicit approval when the whole target would exceed the scene scope.

In the desktop check, a later signal was absent from strict search at order 10 and present in both prose and a fact at order 20. Free-form notes stayed absent at both cutoffs. Offline tests cover flashbacks, event changes, ambiguous dates, source coordinates, and stale approvals. Within-scene spoilers still require author review.

## 5D · Interrupted Save All

Stopping after a file write and before its acknowledgement could leave both that item and untouched items unconfirmed. Device-local receipts now support a comparison with protected work, disk and current tabs. A content match can help resolve uncertainty without claiming who made the write. A retry is explicit, per target and guarded against stale versions. Missing evidence and legacy receipts still require manual review.

The desktop interruption test stopped the process after the first write in a two-target batch. Both targets still showed pending on restart. Only the manuscript matched disk. Changing the open note then invalidated its live match, and the first save remained intact.

## 5E · Search and editor measurements

The original 40,000-sentence probe encoded 40,001 passages on each new page. The revised opt-in test used the installed Potion Base 8M encoder on synthetic saved content. The following times measure local debug-build ranking and reuse, excluding user-interface rendering.

| Sentences | Cold | Median repeat | First different query |
| ---: | ---: | ---: | ---: |
| 16,384 | 977 ms | 2.19 ms | 118 ms |
| 20,000 | 1,260 ms | 2.00 ms | 152 ms |
| 40,000 | 1,958 ms | 3.56 ms | 299 ms |

Repeated pages and alternate queries matched uncached totals, scores and anchors with zero new passage encodes in these fixtures. The 49,152-vector limit and the separate 65,536-row ranking limit bound reuse. Large collections, changed scopes and uncached drafts can still require new work. These measurements say nothing about semantic relevance or cold-start improvement.

The editor benchmark now separates the first animation frame from the subsequent interval. In three 200,000-word single-line browser runs under build load, the slowest samples spent 449–481 ms between frames with no overlapping reported long task. A native WebView paragraph run also showed a delayed first frame. These observations do not isolate a single cause. Renderer settings remain unchanged. In separate desktop checks, both insertion and paste of 990,019 characters across 2,000 scenes survived exact save and undo.
