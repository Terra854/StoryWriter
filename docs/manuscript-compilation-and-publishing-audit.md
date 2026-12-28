# StoryWriter manuscript compilation and publishing audit

Reviewed commit `30a7fd4` on Windows on 2026-12-27. The first section records implementation and retesting. The original audit follows it. It covers the File menu, React dialogs, desktop commands, Rust services, on-disk results and relevant tests. All runtime experiments used disposable projects, isolated application data and synthetic writing in the Windows release app. No model, author project or external publishing service was needed.

## Implementation follow-up

The original findings below describe commit `30a7fd4`. The updated File menu now separates **Compile manuscript**, **Export project content**, **Import clean files** and private backup. The [compiler](../src-tauri/src/services/import_export/compiler.rs), [editable package writer](../src-tauri/src/services/import_export/editable.rs) and [import service](../src-tauri/src/services/import_export/intake.rs) share the same desktop operation controls. See [author workflows](author-workflows.md#compile-a-manuscript) and the [format guide](project-format.md#publication-settings-and-editable-exchange) for operating instructions and limits.

### Findings revisited

| Risks | Implemented behavior and evidence |
| --- | --- |
| R1, R6 | Editable export starts with world content off. Its ordered inventory identifies each story and uses relative paths. Two-story and duplicate-ID regression checks cover the ownership boundary. Publication renders approved prose and metadata only. Source comments and raw headers can still be present in editable files. |
| R2 | A dirty chapter required an explicit decision. Selecting the saved copy excluded the unsaved sentence from a published PDF. Save all and review included it in a later editable export. A concurrent first-then-last edit during a 100-chapter export stopped publication and left the requested target absent. Profile and chapter sidecar changes also invalidated reviews. |
| R3 | The application refused a used destination. A forced process exit left no folder under the requested final name. A retry published exactly 100 bodies plus one inventory. The interrupted hidden sibling retained staged content. Keep the parent private. Ordinary errors and cancellations clean up their own stage. |
| R4 | On the final interrupted 80-file trial, the reopened project had the starter and 32 committed additions. Resume produced exactly 81 distinct chapters, including the starter. The earlier trial stopped at 16 and also finished with 81. A deterministic test edited a completed item before retry. Its newer text survived. |
| R5 | Two editable export/import cycles preserved body bytes, title and summary. Separate checks cover indentation, mixed endings, byte-order marks, duplicate copies, unsupported files, split and merge, and a comment spanning an omitted scene. Folder imports retain the writing tab. |
| R7 | The desktop rendered all three dialogs at 760 × 560 without horizontal overflow. The browser keyboard scenario exercised focus wrapping, Escape, shortcut isolation and fresh consent on reopening. A PDF worker rendered the actual reviewed pages in the packaged WebView. |
| R8 | Reviewed operations run off the desktop event loop. The package writer limits independent flushes to eight workers. Cancellation and scale results follow. |
| R9 | Independent reads of the five desktop artifacts confirmed title, ordering, final passage and absence of the private fixture markers. The reviewed PDF matched the written bytes. Word opened a separate synthetic DOCX with named headings. A second parser checked emphasis and breaks. EPUBCheck reported no errors or warnings for both continuous and split layouts. An independent ebook reader followed the navigation links. |

### Windows release measurements after integration

A 500-chapter text edition contained 202,006 words, including the synthetic markers and public front matter. The preview count uses the editor’s word rules, excluding punctuation-only dividers. The keyboard-accessible Cancel action and progress appeared 39 ms after starting review. Cancellation returned to the dialog in 106 ms. A full text preview took 3,343 ms and publication took another 58 ms. The stop request sent 20 ms after starting a text review returned a cancellation 39 ms from the start. A separate 100-file manuscript import took 294 ms for review and 427 ms to create the items. A 250-note import including review took 3,388 ms.

The table shows **review time + publication time** in milliseconds for editable packages, including desktop communication. Every trial used a fresh destination. During the 100- and 500-chapter writes, unrelated settings reads took 3–6 ms. The earlier synchronous test observed 625 ms. These are individual timings under different cache and machine loads. The new workflow adds explicit review, full rereads, durable writes and output verification. Repeated chapter exports can take longer than the baseline even while other commands remain responsive.

| Fixture | First | Repeat 1 | Repeat 2 |
| --- | ---: | ---: | ---: |
| 1 chapter | 4 + 24 | 5 + 31 | 3 + 16 |
| 100 chapters | 820 + 146 | 17 + 259 | 60 + 264 |
| 500 chapters | 1,871 + 757 | 140 + 563 | 148 + 509 |
| 25 world entries | 7 + 50 | 6 + 43 | 6 + 46 |
| 100 world entries | 15 + 118 | 14 + 108 | 14 + 115 |
| 250 world entries | 45 + 204 | 41 + 212 | 34 + 219 |

### Verification

The integrated release gate passed lint, 499 frontend tests, the production build, 564 core Rust tests and 339 harness checks across 36 targets. Some targets overlap. The separate performance command passed 36 tests. Browser smoke passed 32 cases across desktop and compact viewports, with the editor-only benchmark cases skipped by design. The separate production editor benchmark completed all 15 runs. Median p95 key-to-frame intervals across three runs per fixture ranged from 10.7 to 21.0 ms. An individual 200,000-word curly-apostrophe sample reached 496 ms during concurrent testing. These timings cannot establish a universal responsiveness guarantee.

The Windows release executable was built without an installer. The final synthetic checks exercised native menu actions, actual desktop commands, physical output files and reimport. No live model or author data was used.

### DOCX table import follow-up

The Word reader now imports ordinary table rows in document order, including tables that hold all the visible writing. It separates cells with a pipe, escapes literal pipes, and joins nonempty paragraphs within a cell with a slash. Empty cells in a populated row keep their place. Cell headings stay inside their rows so they cannot become chapter titles when splitting an import.

The reader uses the same direct emphasis and visibility checks as body paragraphs. It skips deleted rows, deleted cells and merged continuations without walking their content. It never allocates columns from a supplied span count. Conversion notices identify flattened layout, tracked changes and unsupported structures. The [offline fixtures](../src-tauri/src/services/import_export/office/tests.rs) cover row ordering, literal separators, Unicode, table-only writing, hidden text, deletion and unsupported nested content.

### Remaining limits

The native checks ran on Windows. Linux and macOS desktop behavior, physical power loss and exhausted storage remain unverified. PDF uses the installed application's bundled Libertinus fonts and rejects unsupported writing directions or missing glyphs, with a 5,000-page limit. DOCX intake converts paragraphs and simple tables to text. Nested tables, merged layout and inherited style semantics remain unsupported. Images and linked files require separate handling. A source can contain unmarked private prose that a markup filter cannot identify. Inspect every release copy.

---

## Original audit

This section records the earlier behavior. Source links point to the original reviewed revision.

### Decision for 006

**Start with a reliable way to give someone one reviewed manuscript.** Today the File menu exchanges individual editable files. A writer can finish a book in StoryWriter and still has to save every intended edit, separate private material, reconstruct chapter order and assemble a reading copy elsewhere. Adding file formats to the current export loop would carry its selection, privacy and failure behavior into each format.

Keep three distinct promises in the existing File menu.

| Action | What the author should get |
| --- | --- |
| Compile manuscript | One reviewed story, in an explicit reading order, containing approved prose and publication metadata only. |
| Import or export editable content | A reviewed set of new project items or a portable set of editable sources. World material requires a separate, explicit choice. |
| Back up or restore | A faithful private project copy, including the planning and history needed for recovery. Keep the existing backup workflow separate. |

**Until the first fixes ship**, save every chapter you intend to share, choose a fresh empty folder outside the project, disable **World entries**, check which stories were exported and inspect the Markdown for comments, headers and links. Share only the intended files. The current manifest can contain the absolute destination path. Before a large import, back up the project. After an interruption, check which items already exist before retrying.

## Risk register

Priorities are recommendations for sequencing. P0 should block sharing through a new compiler, P1 should block general release of the affected workflow, and P2 covers expansion after the underlying behavior is reliable.

| ID | Priority | Evidence and impact | Release condition |
| --- | --- | --- | --- |
| R1 | P0 | Default export included a private world note. A later manuscript-only run left the old note in the same folder. | Explicit scope and a fresh output containing only approved material. |
| R2 | P0 | A visible unsaved edit was absent. Concurrent disk edits produced a book whose first and last chapters never coexisted in those versions. | Preview and output use the same reviewed sources. Changes trigger review. |
| R3 | P0 | An unrelated `manifest.json` was replaced. Errors and forced exit left partial files alongside the chosen destination's contents. | Exclusive publication with no overwrite or visible partial package. |
| R4 | P1 | Repeating an interrupted 80-file import duplicated the 12 chapters already committed. | Review before writing, recoverable batch state and safe retry. |
| R5 | P1 | A title changed, a summary became prose and indentation disappeared on ordinary text conversions. | Explicit text rules and repeatable round trips for supported content. |
| R6 | P1 | Empty or stale selections could broaden scope or produce an empty success. Two stories could export the same bare chapter ID. | Explicit ordered identities, validated at both preview and execution. |
| R7 | P1 | The dialogs lost keyboard focus, retained stale state and offered no content preview or cancellation. | Accessible review and clear operation lifecycle with accurate outcomes. |
| R8 | P1 | A 500-chapter export took 3.45 seconds on first use. An unrelated command waited nearly the duration of a separate export. | Bounded background work, usable cancellation and measured responsiveness. |
| R9 | P2 | No reader-format renderer, structured import, publication metadata editor or saved layout preset was found. | Introduce formats individually with fidelity and compatibility checks. |

## 1. Manuscript assembly and reading order

The [File menu](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src/app/StoryWriterUI.tsx#L3984) opens the [content dialogs](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src/app/StoryWriterUI.tsx#L8631). The [export loop](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L64) walks [workspace documents](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/project_store/project_lifecycle.rs#L97), reads each saved body and writes a separate Markdown file. There is no combined artifact, table of contents, scene selection or part assembly. The order of the returned array followed the workspace in a three-chapter trial. The titles were Chapter 1, Zulu, Alpha. Sorting the files by name put Alpha first.

Two stories called `Book One` and `Book-One` each owned `chapter-1`. Both landed in the same normalized folder, with a suffix on the second file. The manifest listed `chapter-1` twice and omitted the owning story. The existing rejection of an ambiguous bare chapter filter worked, and filtering to one story worked. Preserve both guards.

**Recommendation.** Start with one explicitly chosen story. Build an ordered list keyed by project, story and chapter, with source versions and optional selected scene ranges. Default to narrative order. Keep author overrides local to this compilation. Preserve explicit ordinals and stable ownership in editable packages. Never reconstruct the sequence by sorting filenames. Reuse [guarded chapter reads](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/document_store/scenes.rs#L24) and the [project's scene identity rules](project-format.md#scene-plans-and-structural-history). Block unresolved scene selections for review.

## 2. Output formats and portability

Only Markdown files and a JSON inventory are produced by [project content export](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L156). The inventory includes project identification and the target path. It omits scene plans, authoritative world facts, revisions and other state required for restoration. Even a complete export is unsuitable for recovery. In a separate test an existing local SVG and linked Markdown appendix sat beside the input file. Both references survived verbatim but neither target was copied on import or export. Neither step warned.

| Proposed output | First useful contract | Gate before enabling it |
| --- | --- | --- |
| Markdown | Single ordered reading copy, plus a distinct editable folder option. | Verify headings, separators, escaping, stable relative paths and declared conversion losses. |
| Plain text | UTF-8 reading copy with intentional paragraph and scene spacing. | Compare the actual output text with preview, including punctuation, verse and line endings. |
| DOCX | Editable handoff with named paragraph styles, headings, emphasis and chapter breaks. | Open in independent word processors. Check navigation, visible text and formatting. Reimport the supported subset. |
| EPUB | Reflowable chapters, navigation, book metadata and local assets. | Validate the packaged book, traverse navigation and compare reading order in independent readers. |
| PDF | Fixed pages with embedded or explicitly substituted fonts and reviewed page geometry. | Preview the actual generated pages. Check clipping, missing glyphs, page breaks, headers and selectable text. |

This order is proposed. No DOCX, EPUB or PDF renderer was exercised. First inventory links and assets, resolve approved files against an explicit source root, report missing targets and prevent implicit network retrieval. Keep local filesystem paths out of reader files and portable inventories.

## 3. Import coverage and batch behavior

The [picker](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src/features/import-export/project-content.tsx#L187) accepts multiple Markdown or text files. The [service](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L203) handles each path in request order. Each success creates a new draft chapter or world entry. Story defaults to the active story or the first available story. World import can use the first category or create one. An invalid requested story was skipped correctly. An unrecognized import mode (`worldEntry`) silently became a manuscript through the [fallback branch](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L356).

A mixed 20-path request produced 14 imports and six skips with status `complete`. The original inputs were unchanged. UTF-16, malformed UTF-8, blank text, a DOCX extension, a folder and a missing file were skipped. The folder was described as missing. Uppercase `.MD` worked. A valid UTF-8 string containing a NUL was accepted. A byte-order mark before the first heading prevented title extraction. A heading alone created a blank chapter. The UI did show skip counts and reasons.

**Recommendation.** Separate discovery from creation. List original paths locally, encoding, titles, destination, order, duplicate candidates, warnings and the exact items to create. Offer explicit decisions on repeated paths and identical content. Validate modes, target ownership and changed sources before writing. Give unsupported encodings and directories specific messages. For folder import, show the proposed hierarchy and order, bound traversal and handle cycles and linked paths deliberately. For DOCX, define a supported subset and flag comments, tracked changes, tables, notes and images before conversion. Do not execute active content or fetch external resources.

## 4. Heading recognition, chapters and scenes

The [text cleaner](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L372) discards initial blank lines and consumes one leading `# ` heading, even in TXT. It falls back to a transformed filename. Additional headings stay in the same chapter. A multi-heading Markdown file produced one chapter with two scenes. A fenced heading and divider stayed inside the example and created no extra scene in the fixture.

The [scene scanner](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src/features/editor/scene-boundaries.ts#L10) understands leading front matter, fences, UTF-16 offsets and standalone runs of at least three matching hyphens, asterisks or hashes. A spaced `* * *` is different. An outline heading does not automatically establish a new chapter.

**Recommendation.** Default to one file per chapter for compatibility. Let the author preview a split by heading level, numbered chapter line or chosen delimiter. Display source ranges and allow merging, renaming and reordering before import. Use literal TXT by default. Share fixtures with the editor and Rust scene logic for front matter, dialogue, fenced examples, repeated dividers, empty sections and unusual line endings. Every source passage should have one visible destination or an explicit exclusion.

## 5. Text fidelity, typography and round trips

The [import cleanup](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L372), [title writer](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L400) and [world summary writer](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L124) are asymmetric. Three small cases demonstrate the difference.

| Starting material | Observed result | Required behavior |
| --- | --- | --- |
| `# A` followed by a blank line, `# B` and prose | Import used A as title. Export saw the body already began with a heading and omitted A. Reimport used B as title. | Keep metadata title and authored headings distinct, even when they look alike. |
| `Private harbor clue. More details.` in a world entry | The derived summary `Private harbor clue` was prepended to the notes. Reimport incorporated it into the next summary, and a second export grew again. | Store summary separately for editable exchange. Render it once only if explicitly selected. |
| Four initial spaces, indented second line and trailing whitespace | Leading indentation on the opening line vanished. Interior indentation survived. Line endings normalized and trailing whitespace disappeared. | Preserve intentional whitespace, hard breaks, verse and code. Document any newline conversion. |

The [formatted Markdown editor](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src/features/editor/formatted-markdown-editing.extension.ts#L120) decorates the editing viewport. A compiler needs a complete document independent of scrolling and editor state. Parse once into ordered blocks with source references. Keep textual content separate from typography, first-line indentation, paragraph spacing and scene separators. Offer a conservative style first. Typography changes should be explicit and reversible in preview. Preserve unknown material in editable exchange and surface unsupported blocks before rendering a reading copy.

## 6. Publication metadata and private material

The [project manifest](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/models/project_manifest.rs#L7) and [story model](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/models/story.rs#L18) describe a writing workspace. They lack a publication record for byline, copyright, language, dedication and front or back matter. A project name may be a working title. A story logline can reveal the ending.

The native default export included world notes. Private scene title and synopsis markers stored outside the prose were absent, consistent with the [author guide](author-workflows.md). Private text inside leading YAML and an HTML comment was copied verbatim. An inserted chapter heading displaced the YAML from the beginning of the file. Merely disabling world export cannot remove private text embedded in prose.

**Recommendation.** Make publication details optional and story-specific. Show the exact title, pen name, language, rights line, dedication and ordered front and back matter. Never infer author identity from the machine, project path or profile. Keep private scene plans, lore, reviews, facts, prompts, history and internal IDs outside reader formats. Detect source comments, front matter and local links, and let the author inspect proposed exclusions. Never rewrite the source as a side effect. Use optional local JSON compatible with [format 1.0.0](project-format.md), verify older projects open unchanged and include any saved configuration in backup and restore tests.

## 7. Selection, numbering and presets

The [export form](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src/features/import-export/project-content.tsx#L38) enables both content classes. Its [API](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src/features/import-export/project-content.api.ts#L20) can send selection arrays, but the form sends only broad switches and paths. The [filter logic](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L40) treats an empty set as unrestricted. A command-level test with blank-only story and chapter filters exported all 16 chapters. A nonexistent story returned `complete` with zero files and no warning. A missing chapter produced a skip with the same status. These are command-level edge cases, separate from the two visible switches.

**Recommendation.** Require explicit choices for all, selected and none. Reject malformed, empty or stale selections without broadening scope. Show ordered chapter titles, inclusion count, excluded drafts, word count and unresolved items. Support include/exclude, reorder, start number, numbering style, authored title handling, chapter breaks and a scene separator. Save reusable formatting choices separately from project-specific selections. A preset should never silently restore private content consent or a previous destination.

## 8. Preview, accessibility and operation state

Neither dialog provides a content preview. Opening either left focus on the page body. Tabbing from the final export control left the dialog and Escape left it open. The two switch buttons exposed no pressed or checked state. Reopening export retained both the folder and previous success message. Reopening import retained source paths. This was tested within one project. Cross-project carryover remains unverified. The initial dialogs fit at 760 × 560, with export also checked at 800 × 600 and import at 1280 × 820. These measurements exclude long error lists and zoom.

The [dialogs](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src/features/import-export/project-content.tsx#L77) disable footer actions while busy but leave the header close action available. Closing a panel has no cancellation contract. In a UI import with a duplicate path and a blank source, two chapters were created and one source skipped. The persisted active document became the second new chapter while the sole open tab still showed the original unsaved draft. That discrepancy needs a deliberate focus policy. No draft loss was observed.

**Recommendation.** Preserve the current design and add a keyboard-accessible review step. Use the [story outline](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src/features/editor/story-outline.tsx) as a local dialog reference. Set initial focus, contain Tab, restore focus, expose switch states and announce progress and errors. Reset results when inputs change. Bind paths, results and operations to one project. Make closing, cancelling and retrying distinct. Preserve the writing tab and offer an explicit action to open imported items.

Generate preview from the same reviewed content and options used to generate the final file. Show the actual text for text outputs and actual rendered pages for fixed layout. Label a reflow or word-processor preview as approximate where pagination depends on the reader. Surface every exclusion or conversion warning alongside a jump to the source.

## 9. Consistency, collisions and recovery

### Source freshness

With manual saving enabled, the editor visibly contained an appended sentence. File → Export project content wrote the saved version without warning. The draft remained visible and disk prose was unchanged. The dialog receives a workspace and path. The [backend](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L79) reads the chapters from disk one at a time.

In a 100-chapter run, after output began, the test changed chapter 1 on disk and then chapter 100. The completed export contained the old first chapter and new last chapter. That pair never existed together on disk. A successful command alone cannot establish consistency.

**Required safeguard.** Show dirty and conflicted sources across selected tabs. Offer save and review, an explicit saved-version choice, or cancel. Capture the exact content, order, metadata and settings reviewed, with versions for the bodies and sidecars. Recheck the full selection after capture and before publishing. If it changed, withhold publication and identify the affected source. Render only from the reviewed snapshot. An operation must never silently save a draft.

### Destination and interruption probes

| Reproduction in an isolated project | Observed on disk |
| --- | --- |
| Put an unrelated `manifest.json` in the destination and export. Change prose, disable world content and repeat. | The unrelated file was replaced. The new manifest listed one new chapter. The folder still held the prior chapter, private world note and new suffixed chapter alongside that manifest. |
| Make `manifest.json` a directory, or corrupt the selected world entry's facts JSONL. | Each run failed after writing one manuscript. The world detail reader parses facts even though their contents do not appear in the notes export. |
| Remove the third selected body, export, repair and retry. | Two Markdown files survived the error with no manifest. Retry left five Markdown files and one manifest for three chapters. |
| Choose a subdirectory of the current project. | Export succeeded inside the source tree. No isolation warning appeared. |
| Stop the release process during a 100-chapter export, reopen and retry in the same folder. | 23 files survived without a manifest. Retry reported 100 chapters. The folder contained 124 files including the new manifest. |
| Stop during an 80-file import, reopen and retry all 80. | The original chapter and 12 new chapters each had both a body and a metadata file. All input files were unchanged. Retrying created 80 more chapters, leaving 93 total and 12 duplicate titles. |

The exact interruption counts depend on timing. The [destination writer](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L412) checks for an existing filename, suffixes duplicates and writes into the final tree. The [manifest write](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L175) replaces an existing file unconditionally. This is the destination inventory, distinct from the source project's `storywriter.project.json`. The [chapter](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/document_store/create_chapters.rs#L85) and [world](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/world_store/create_world_entries.rs#L71) creation paths commit individual items. The [batch response](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L249) is assembled afterwards. Individual save recovery cannot tell a later retry which batch members already succeeded.

**Required safeguards.**

1. Validate the chosen parent, resolved project boundaries, names, collisions and planned outputs before writing. Reject destinations inside the project, including aliases. Create a new named package or a new single file. Never merge into an unrelated folder or silently replace its inventory.
2. Adapt [backup staging and exclusive publication](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/project_store/backup.rs#L258). Write privately on the destination volume, validate the entire inventory, recheck sources, then publish exclusively. Handle a racing destination safely. Recover only staging data positively identified as belonging to the app. Never clean unrelated files.
3. For import, reuse the [save journal](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/project_store/atomic_write.rs) for bounded atomic changes. For larger jobs, persist a local operation record with source versions, target identities and committed outcomes. Resume pending items after interruption. Let authors intentionally import duplicates. Guard any rollback against subsequent author edits.
4. Report completed, partial, skipped, cancelled and failed outcomes separately. Preserve actionable per-item reasons and let the author retry only affected inputs. Keep the local recovery record out of shared output.

## 10. Performance, Unicode and compatibility

These are elapsed release desktop command times in milliseconds, including the desktop bridge. Each export used a fresh destination. The manuscript cases divide approximately 200,000 words across different numbers of files. The world-only cases use short notes. The first call and two repeats are separate observations on one machine. OS cache state was uncontrolled.

| Export fixture | First | Repeat 1 | Repeat 2 |
| --- | ---: | ---: | ---: |
| 1 chapter | 8.2 | 7.5 | 7.1 |
| 100 chapters | 623.3 | 92.4 | 96.3 |
| 500 chapters | 3,446.4 | 273.1 | 276.2 |
| 25 world entries | 208.7 | 38.4 | 37.4 |
| 100 world entries | 1,035.3 | 311.1 | 314.4 |
| 250 world entries | 3,366.2 | 1,595.2 | 1,639.0 |

| Short Markdown files imported | Chapters, two fresh projects (ms) | World entries, two fresh projects (ms) |
| ---: | ---: | ---: |
| 10 | 152.0 / 99.1 | 129.5 / 96.0 |
| 50 | 668.6 / 531.9 | 622.1 / 473.7 |
| 100 | 1,507.5 / 1,269.8 | 1,262.5 / 995.3 |

In a separate 642 ms export, a settings read issued after output began took 625 ms. Four idle reads took 2.1–2.9 ms. This indicates interference with another command. It does not measure rendering freezes or isolate their cause. The 500-chapter response serialized to about 287 kB.

The [desktop commands](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/cmd/import_export.rs#L16) are synchronous. Each selected [world detail read](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/world_store/edit_world_entries.rs#L57) parses facts and refreshes a full workspace that the export loop discards. Each imported [chapter](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/document_store/create_chapters.rs#L35) reads workspace state before and after saving. The world creation path also returns a refreshed workspace per item. These repeated scans explain why item count deserves a separate benchmark from prose length. Their precise share of elapsed time needs profiling.

**Compatibility findings.** Japanese prose, a supplementary character, emoji and combining marks survived the tested body conversion. The [filename builder](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/src/services/import_export/project_content.rs#L437) keeps only ASCII letters, digits and selected separators. The titles `星辰` and `🌞` became `untitled.md` and `untitled-2.md`. `Résumé` became `Rsum.md`. In a mixed import a 272-character derived title failed with Windows error 123 while its sibling succeeded and the batch reported completion.

**Recommendation.** Use bounded background work with progress and cancellation between safe steps. Reuse one validated inventory and focused reads, refresh the workspace once per completed batch and page large previews and reports. Preserve display titles separately from portable filename rules. Budget for suffixes, full path lengths, reserved names, normalization and case collisions. Repeat the same fixtures on Windows, Linux and macOS. Measure first and repeat costs, unrelated command latency, cancellation delay and peak in-flight content. Set numerical budgets after collecting comparable baselines. Never let an optimization skip freshness checks.

## Proposed delivery order and release evidence

1. **Protect current file exchange (R1–R4, R6).** Default to manuscript only, validate scope and drafts, isolate destinations, publish exclusively and make interrupted imports resumable. Reproduce each failure in section 9 with controlled fault injection. Verify previous files and source bytes survive, and retries produce exactly the intended set.
2. **Compile one reviewed story (R2, R5–R8).** Create a shared ordered document from guarded reads. Carry source references through parsing, inclusion decisions, preview and rendering. Start with Markdown and TXT. Test two stories with repeated local IDs, titles out of alphabetical order, a hidden plan, a comment, a dirty tab and an external edit during review. Confirm only approved prose reaches the final artifact.
3. **Make editable exchange predictable (R4–R8).** Add a dry run for file and folder import, reviewed splits, duplicate handling and loss reports. Test two complete export/import cycles for title, body, summary, whitespace, scene boundaries and linked resources. Check a changed source after preview and a retry after an author edits a previously imported item.
4. **Add richer handoff and publishing formats (R9).** Prioritize DOCX for editing, then EPUB and PDF as separate milestones. Reuse selection, metadata, preview, privacy and publication safeguards. Require each format's compatibility checks from section 2 before enabling it. Keep model assistance optional and outside the critical path.

For every milestone, exercise the keyboard flow, project switching, small windows, zoom, empty and long error lists, cancellation, disk-full and permission failures, and a competing destination created during publication. Confirm backup and recovery still preserve private author data. Retain the existing local Markdown, JSON and JSONL sources of truth.

### Evidence and limits

The focused suites passed **20 Rust tests and 23 frontend tests** at the reviewed baseline. The [export tests](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/tests/import_export/export-project-content_service.rs), [import tests](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/tests/import_export/import-clean-project-content_service.rs), [scene tests](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/tests/scene_structure.rs) and [structural edit tests](https://github.com/Terra854/StoryWriter/blob/30a7fd4ddbbf6a818bf08295b0a08da7f6147795/src-tauri/tests/structural_edit_tests.rs) establish useful behavior for ordinary files, missing selections, ownership and structural operations. The frontend dialog tests exercise mocked boundaries. The native failures above were separate exploratory probes. They need permanent regression cases.

```sh
cargo test --locked --manifest-path src-tauri/Cargo.toml --test import_export_tests --test structural_edit_tests --test scene_structure --test markdown_projection_tests
npx vitest run src/features/import-export src/features/settings/export-project-content.test.tsx src/features/settings/import-clean-project-content.test.tsx src/features/editor/scene-boundaries.test.ts src/features/editor/story-outline.test.tsx
```

This audit did not run the full release suite, exercise real author projects, test other operating systems or evaluate third-party renderers. Process termination simulated an interrupted operation, without simulating power loss or storage failure. Timings are diagnostic samples. The suggested scope and release order are recommendations, and no product behavior has changed.
