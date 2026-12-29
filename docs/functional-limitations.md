# Author workflow limits

This is a guide to the boundaries that remain after the reliability improvements. See [author workflows](author-workflows.md) for the controls and [project format](project-format.md) for the files they preserve.

## Protecting work

| Workflow | What works now | Where an author decision is still needed |
| --- | --- | --- |
| Daily backup | A verified copy of saved files runs on opt-in, then when due while this project is open. A failure leaves the previous copy intact. | Choose a trusted independent drive. Anyone with access to the backup folder can read its contents. Keep the newest copy in place. Reviewed older copies can be moved aside. This frees no space until you remove them yourself. The schedule cannot run while the app is closed. |
| Recovery and merge | Private checkpoints protect recent typing. Review individual overlapping changes in versioned chapters and world notes. | A checkpoint can lag behind typing. Compact checkpoints reduce duplicate bytes but cannot protect edits still in memory. Save all can partially succeed. Compare unconfirmed writes before retrying. Identical content cannot prove who wrote it. Reconcile renamed chapters, linked passages and unverified ancestors manually. Keep a separate copy before reloading. |
| History | Revisions preserve saved work across sessions. Recently closed tabs have a bounded undo cache. | A closed tab can lose its undo history. Restoring an older manuscript revision keeps the current title. |

## Working with a story

| Workflow | What works now | Remaining boundary |
| --- | --- | --- |
| [Local model](model-profiles.md#start-and-stop-from-the-repository) | A foreground launcher checks local files and supervises its own loopback server. | Install the runtime and weights separately. Model speed, context and reasoning depend on the selected configuration. A complete audit can miss a contradiction. |
| [Evidence and continuity](author-workflows.md#find-evidence) | Exact search works without a model. Optional local similarity ranking finds related passages in permitted sources. | The small English model can miss paraphrases and return unrelated matches. Saved vectors are reused in memory. Each page rechecks eligibility. Repeated pages can reuse bounded rankings. Cold searches and changed queries can still score the entire eligible set. Drafts can reuse matching saved passages. Changed passages are encoded again. Check each quotation and its chronology. Matching wording cannot prove a correction is true. Timeline questions cover a limited set of English actions and date cues. |
| [Knowledge and causes](author-workflows.md#worldbuilding) | Authors can record who learned a fact and when, label relationships and link accepted causes. Scene review checks recorded knowledge and validity. | Within-year order is optional and author-supplied. Precise cutoffs exclude uncertain same-year evidence. Unrestricted facts do not prove knowledge. Links are author assertions. The app checks references, cycles and dates but cannot infer motives or prove causality. Strict scene filtering omits notes and unverified supporting chapters. Strict edits start with the selection alone. The active target, broader research and undated details within otherwise eligible scenes can still reveal later events. |
| [Scene organization](author-workflows.md#story-outline-and-scenes) | Dragging opens a move preview. Organize supports keyboard input and destinations on another page. | Moves stay within one story. The outline uses textual separators. Repeated passages or substantial external rewrites may require a plan to be reassigned. |
| [Large projects](performance-and-scalability-audit.md) | The active tab can be edited while other saved tabs load. The editor reuses unchanged matches and verifies link choices against the original text. | Search can be stopped and resumed. Initial reads, index rebuilds and whole-chapter operations still depend on project size, storage and machine load. Explicit links, multiline aliases and very long chapters can still produce typing stalls. |
| [Exchange and publishing](author-workflows.md#exchange-editable-files) | Large editable packages are grouped into independent parts. DOCX tables preserve readable rows and cells. | Import parts in order. Keep verified chunks together. Use Split by size for loose Markdown and text over 16 MiB. Sources beyond the aggregate review budget need manual splitting. Only verified interrupted editable exports qualify for reviewed cleanup. Check complex formatting, linked assets and private prose. The built-in PDF renderer requires supported left-to-right text. |

## Checks for future changes

- Test recovery from a separate folder with the original project unavailable. Check the restored text and revisions, including a failed restore that must leave the destination unused.
- When changing retrieval, measure misses and wrong-story matches separately. Preserve the original quotation, owner and position. Test a conflict between a required pin and a narrower scope.
- When changing file handling, compare complete project opening and first search on the same fixture. Include interrupted imports, mixed world and manuscript packages, and a reopened project.
- Validate native file pickers, pointer interaction and large-project behavior on each supported operating system. Browser tests with a simulated desktop bridge cover only the web interface.
