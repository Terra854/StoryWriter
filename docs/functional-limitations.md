# Author workflow limits

This is a guide to the boundaries that remain after the reliability improvements. See [author workflows](author-workflows.md) for the controls and [project format](project-format.md) for the files they preserve.

## Protecting work

| Workflow | What works now | Where an author decision is still needed |
| --- | --- | --- |
| Daily backup | A verified copy of saved files runs on opt-in, then when due while this project is open. A failure leaves the previous copy intact. | Choose a trusted independent drive. Anyone with access to the backup folder can read its contents. Keep the most recent one in place and manage older copies yourself. The schedule cannot run while the app is closed. |
| Recovery and merge | Private checkpoints protect recent typing. Separate line changes in a versioned chapter can be combined in a reviewed draft. | A checkpoint can lag behind typing. Save all can partially succeed. Combine overlapping edits, renamed chapters, linked passages and world entries manually. Keep a separate copy before reloading. |
| History | Revisions preserve saved work across sessions. Recently closed tabs have a bounded undo cache. | A closed tab can lose its undo history. Restoring an older manuscript revision keeps the current title. |

## Working with a story

| Workflow | What works now | Remaining boundary |
| --- | --- | --- |
| [Local model](model-profiles.md#start-and-stop-from-the-repository) | A foreground launcher checks local files and supervises its own loopback server. | Install the runtime and weights separately. Model speed, context and reasoning depend on the selected configuration. A complete audit can miss a contradiction. |
| [Evidence and continuity](author-workflows.md#find-evidence) | Exact search works without a model. Optional local similarity ranking finds related passages in permitted sources. | The small English model can miss paraphrases and return unrelated matches. Each request and page scans the permitted text again. Check each quotation. |
| [Knowledge and causes](author-workflows.md#worldbuilding) | Authors can record who learned a fact and when, label relationships and link accepted causes. Scene review checks recorded knowledge and validity. | Dates use whole years. Unrestricted facts do not prove knowledge. Links are author assertions. The app checks references, cycles and dates but cannot infer motives or prove causality. Notes and chapters can still reveal later events. |
| [Scene organization](author-workflows.md#story-outline-and-scenes) | Dragging opens a move preview. Organize supports keyboard input and destinations on another page. | Moves stay within one story. The outline uses textual separators. Repeated passages or substantial external rewrites may require a plan to be reassigned. |
| [Large projects](performance-and-scalability-audit.md) | Chapter and world metadata can be read concurrently with bounded work. | Initial reads, index rebuilds and whole-chapter operations still depend on project size, storage and machine load. File-scan timings do not predict the time to first editable text. |
| [Exchange and publishing](author-workflows.md#exchange-editable-files) | Large editable packages are grouped into independent parts. DOCX tables preserve readable rows and cells. | Import parts in order. A single oversized file needs manual splitting. Check complex formatting, linked assets and private prose. The built-in PDF renderer requires supported left-to-right text. |

## Checks for future changes

- Test recovery from a separate folder with the original project unavailable. Check the restored text and revisions, including a failed restore that must leave the destination unused.
- When changing retrieval, measure misses and wrong-story matches separately. Preserve the original quotation, owner and position. Test a conflict between a required pin and a narrower scope.
- When changing file handling, compare complete project opening and first search on the same fixture. Include interrupted imports, mixed world and manuscript packages, and a reopened project.
- Validate native file pickers, pointer interaction and large-project behavior on each supported operating system. Browser tests with a simulated desktop bridge cover only the web interface.
