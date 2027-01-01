# Author Workflow Guide

You can write, search, review world facts, restore history and export a project offline. Assistant requests and continuity audits use a model profile you choose.

## Project Workflow

1. Create or open a StoryWriter project folder.
2. Create stories and chapters from the sidebar or menu actions.
3. Open documents in tabs.
4. Edit story manuscripts or world entries directly as formatted Markdown documents.
5. Save individual documents or use save-all.
6. Close a project or quit only after resolving dirty-document prompts.

When reopening a project, you can edit the preferred tab while the others load. The saved order stays intact. Home refreshes the most recent project’s counts in the background. Counts for other projects reflect the last refresh.

When you switch projects, StoryWriter asks about unsaved work, including background tabs. **Cancel** keeps the current project open. A failed replacement leaves the current workspace available. If a tab is unavailable, restore the missing file or resolve the access problem and use **Retry**.

## Saving and recovering work

Choose **Settings → General → Autosave**. **After delay** saves after one idle second. **On focus change** saves when you leave the editor. **Off** and **Manual** both require an explicit save. All modes keep private crash recovery active.

**Draft protected** means the current edit has a private copy on this device. **Saved** means the project has acknowledged the write. Hover over or focus the protection status to see how long ago the last checkpoint was acknowledged. Private recovery requests a copy after 450 ms idle or on leaving the editor. During continuous typing it targets one second, or two seconds for documents of at least 500,000 UTF-16 units. Busy storage or a blocked editor can delay the write. A sudden exit can still lose typing since the last successful checkpoint. If a checkpoint fails, use the retry control or save immediately. **Save all** checkpoints dirty tabs before writing them in order. If a write fails, review the per-tab results. You can retry an unaffected chapter separately. A saved snapshot can still have newer, unsaved edits. Resolve or cancel any close prompts before starting another save.

After an interrupted or partially successful batch, **Review Save All** lists the original targets, including tabs you closed. **Unconfirmed** means the write may already be on disk. Choose **Compare saved drafts** to compare the protected snapshot, current file and open draft. Matching content cannot establish who wrote the file. Retry an individual target only when offered. If the file changed, the draft advanced or the original evidence is missing, open the tab and resolve differences manually. **Mark reviewed and keep drafts** clears only that report. It leaves the project and private drafts alone.

After an interruption, compare the saved text with the private draft. Check the original folder, especially after moving a project or opening a restored backup. When the folders differ, compare the recovered draft against the open copy. A previous Save All report belongs to its original folder. Opening another copy does not transfer permission to retry its writes. **Restore draft** opens the text for review. Save deliberately or continue editing to resume normal autosave. **Review later** keeps the copy available. **Save separate copy…** writes the draft body to a new Markdown file. **Discard recovery copy** removes that private copy.

When another program changes a file, **Compare with disk** shows the external version beside your draft. With a verified common version, independent line changes can be combined. For each overlapping or ambiguous section, select **Use saved** or **Use draft**. Inspect **Merged preview** before choosing **Open merged draft**. This starts a new undo history and leaves the result unsaved. For world notes, check the saved metadata, fact records and source quotations. Pinning changes the pin without replacing your open draft.

If the project or reviewed file changes before you confirm, compare again. **Discard edits and reload** checks the reviewed disk copy again before replacing the tab. For renamed chapters, linked passages, very large comparisons or older drafts without a trusted baseline, save a separate copy and reconcile the changes manually.

Open tabs keep their undo history while you work. Switching projects, replacing a document from disk or restoring a draft starts a separate editing history, even if the text looks identical. StoryWriter also keeps a limited number of recently closed histories during the session. Reopening a closed tab may start a new undo history if the text changed or the history was evicted. Save important changes and use project revisions for durable history.

## Deletion, history and independent copies

Save or explicitly discard edits before deleting their owner. Use **Story → Restore deleted work…** to recover a saved chapter, story or world entry. Restore the parent story before a separately removed chapter. Resolve any occupied destination first. Deletion retains a project-local copy and is unsuitable for permanently erasing sensitive material.

In history, a manuscript revision restores text through a reviewable diff and keeps the current title. Older unverified snapshots require a fresh review. For a world entry, inspect the metadata and facts before restoring a complete snapshot. If that snapshot had no facts file, a complete restore also removes the current facts file. A legacy notes-only restore leaves current metadata and facts alone. If a project moved, a save was interrupted or a reviewed snapshot changed, reopen and review again. If the history index is damaged, inspect the reported lines and choose **Preserve original and repair history** to retain the old index and keep usable records available. If an interrupted save blocks opening, **Create rescue copy** preserves files separately for inspection. It cannot reconstruct independently damaged files.

Save all wanted changes before **File → Back up or restore…**. Choose a trusted destination outside the project, preferably on a different drive. Anyone with access to a backup folder can read its contents. To create a single copy, enter a folder name and choose **Create backup**.

For automatic copies, expand **Daily backups** and choose **Enable daily backups and back up now**. The first verified copy starts immediately. StoryWriter checks on opening the project and every 15 minutes while it stays open. A new copy is due 24 hours after the last successful scheduled copy. If the drive is unavailable, reconnect it and use **Retry check** or wait for the next check. A failed attempt leaves earlier copies intact. No copies run while the app is closed. Only saved work is included.

The schedule applies to this project folder on this device. Set it up again for a moved or restored project. **Turn off daily backups** stops future copies. Older backups remain until you remove them, so check free space regularly. Keep the most recent daily copy in place. If that folder disappears, automatic copying pauses to avoid writing to a different drive using the same path. Select the destination again to restart. To recover without the original project, use **File → Restore project backup…** on Home. Choose a new folder and open it after verification. See [what a backup includes](project-format.md#independent-local-backups).

In **Daily backups**, use **Review backup storage** to see the saved content size and available space when known. The default keeps all copies. Set a minimum for one review and check the candidate list. Only verified daily copies owned by the current schedule can be selected. Manual, older untracked, altered and unrelated backups stay outside this list.

**Move reviewed copies aside** puts the selected copies in a separate **StoryWriter retired copies** folder on the same drive. Each remains restorable. Moving them frees no space. If you need space, verify a surviving backup before deciding whether to remove any retired copies yourself. Choose destinations outside all backup folders and their contents. If the clock moved backward, check the date and time before retrying.

## Privacy and preferences

Application preferences apply across projects. Wait for the save acknowledgement before relying on a change. If a write fails, retry or discard the pending change. **Settings → Privacy → Local-only mode** blocks new model requests and connection checks, including local servers. It does not withdraw requests already sent. An unreadable privacy setting blocks new requests until it can be validated.

## Manuscript Editing

Choose **File → Revision history…** to review previous versions before restoring a passage. The menu and command palette use the same prerequisites. A disabled command explains what you need to open or select first.

The editor defaults to formatted Markdown mode. Markdown syntax remains the storage format, but the editor should behave like a writing surface instead of exposing raw syntax during normal editing.

Use the formatting toolbar for headings, emphasis, lists, links, code, quotes, scene breaks, and Markdown/source mode when needed.

## Story outline and scenes

Open a manuscript and choose **Story outline** in the files sidebar, beside the current chapter outline. Press Tab to reach a chapter or scene and Enter to open it. The totals include unsaved text in open tabs, including a cleared draft. The outline loads chapters in batches and shows up to 50 rows per page. You can jump to a loaded passage while reading continues. Totals marked **Incomplete** cover only the available chapters. Once reading finishes, **Last page** focuses the last available passage on that page. If a chapter is unavailable, restore the file or fix its permissions, then refresh. Close the outline to return to the editor.

Use the toolbar's **Scene break** between passages. A nonblank chapter with no breaks counts as one scene. Blank chapters have none. Standalone lines made of three or more matching hyphens, stars or hashes divide prose. Consecutive breaks add no empty scenes. Headings and numbered labels remain navigation landmarks. Fenced examples and a recognized leading metadata header do not create breaks. Word counts use the Markdown source and include heading words. A single apostrophe between letters or numbers stays inside a word.

### Plan a scene

To plan a scene before writing its first line, choose **Add scene**, enter a working title under **Or plan without prose**, then review and apply. Planned scenes do not count toward the manuscript total. After writing the passage and saving it, open its **Details** and reassign the plan.

Save the chapter, choose **Details** beside a scene, and enter any title, status, viewpoint, location, participants or private synopsis you want to keep. Choose an exact year or an event and a signed offset in years. You can give events and scenes a nonnegative order within the year. A scene can override its event’s order. Leave the order blank when it is unknown. Use **Review details**, check the change, then **Apply change**. These fields are local and included in project backups. The synopsis is excluded from routine prose export and model input. Anyone who can read project files or backups can read it.

After an external rewrite or repeated passage, a plan can appear as unresolved. Review the original and choose **Details** on an unplanned scene to reassign it deliberately. When two chapters share scene identifiers, check which chapter is the copy. Choose **Make scenes independent** on that copy and review the change. The prose stays in place. Check missing world references before relying on them. A mention in prose does not establish who was present.

### Reorganize and reverse changes

Save or resolve changes in both chapters first. **Add scene** appends new prose. Drag a saved scene by its handle to a new position or chapter on the current outline page. Dropping it opens a preview. Check both sides before choosing **Apply change**. For keyboard access or a destination on another page, use **Organize** to choose a chapter within the same story and the exact placement.

To split a passage, position the cursor in the read-only text. A split keeps the existing plan with the first passage. A merge retains the first plan and keeps the second in scene history. Review both sides and cancel or apply. Check facts quoting a transferred passage. Resolve any link spanning a proposed split before trying again.

Expand **Scene history** in the outline to review and reverse an entire operation, even after reopening. Use **Older changes** and **Newer changes** to check more groups. Pages cover up to 20 project records, so some pages may contain no changes for the current story. A damaged record triggers a warning. Other verified groups remain available. Reversal requires every affected chapter to match the recorded result. A later edit can make a group unavailable. Use **Inspect plans** to read a recorded plan. **Recover as unassigned** previews a separate copy that leaves later prose and existing plans alone. Assign it only after checking the passage. Preserve separate copies before reconciling conflicting work. A reversal adds another history group. Ordinary chapter revision restore still restores a single body.

### Review with a scene date

With the cursor in a saved scene, open search to use its year, or inspect the evidence controls in the AI request preview. A mixed chapter may include unknown dates or viewpoints. Choose a cutoff deliberately when reviewing several scenes. A single cutoff affects the entire request. Author research keeps the broader scope available. In scene mode, **Strict scene filtering** starts on. It withholds free-form world notes and supporting chapters with unsaved changes, uncertain dates, later scenes or an unmatched viewpoint. Each scene must qualify for the whole chapter to appear. With a within-year cutoff, eligible excerpts of a mixed saved chapter can still appear separately. A whole-chapter pin still requires every scene to qualify. Check facts without knowledge restrictions yourself. A date alone cannot establish what a character knows. Broader research and switching the filter off can reveal later events. Inspect all permitted sources before sending. For a large catalog, use the filter and page buttons under **Additional sources**, **Included** or **Excluded**. Filtering only changes the list you see. Changing a selection, pin or exclusion prepares a fresh preview for review.

## Working across panels

Use **Find in chapter** (Ctrl+F on Windows) for literal text in the open manuscript. Enter visits the next match, Shift+Enter the previous one. Escape returns focus to the editor. **Find in project** (Ctrl+Shift+F) searches across the project. Returning to Search in the same project session restores the question and filters and checks the sources again. These questions are not saved with the project.

Use **Help → Getting started** or **Keyboard shortcuts** on Home or in the workspace. The command palette (Ctrl+K) follows the keyboard selection. Focus mode hides the side panels while keeping save and exit available. Temporary narrow layouts leave your wide layout choices intact. The app can reopen a saved chapter at its previous position on this device. A changed file or another copy can open at the start.

Open **Context → Scene planning** to inspect the saved scene, related beats and editorial tasks. Save the chapter before relying on its links. These notes are for the author and do not join an AI request. Open a source plan from a linked task, or reopen planning after visiting a scene to return to its source.

Save a planning form using its own Save button. Editing a chapter and drafting a private task are independent actions. Switching away from an unfinished notebook entry retains it during the current session. If a close prompt appears, choose **Keep editing** to return and save the form. A later cancelled document prompt also keeps unfinished forms. A crash can still lose unsaved private forms.

An edit followed by an intervening save can detach a scene even after Undo restores the wording. In **Storyboard**, use **Review original match** on the detached record. Check the proposed scene, then **Save scene change** to reconnect its plan and references without changing the manuscript. Repeated, missing or already assigned passages require manual review in the story outline.

## Find evidence

Press **Ctrl+Shift+F** on Windows or Linux, or **⌘⇧F** on macOS. Type a phrase to find every occurrence, including repeated matches within a chapter. Use the story, category, status and content filters to narrow results. The story name distinguishes identically titled chapters. **Next page** and **Previous page** move through matches. An incomplete search lists sources the app could not read.

Use Tab and Enter to open a match. Text results select the original words. A fact or event opens its record. If an edit leaves several possible matches, refresh the search and choose again. Open drafts take precedence, even when you have cleared all the text. After an external edit, use **Refresh search**. Resolve an open draft before expecting the saved version to appear.

**Exact wording** is the default and works without a model. Choose **Similar meaning** to find related passages, for example searching for “automobile” to find “car”. A similarity score describes word usage, not factual confidence. Verify the original text. The English model may miss paraphrases, especially unusual names, negations or non-English passages. Each search and page processes the filtered text again.

To set up **Similar meaning** from the repository, run `npm run model:semantic:install` once with internet access. This downloads about 31 MB of pinned [Potion Base 8M files](https://huggingface.co/minishlab/potion-base-8M/tree/bf8b056651a2c21b8d2565580b8569da283cab23). Verify the installation offline with `npm run model:semantic:check`. Files live under `StoryWriter/models/potion-base-8M/<revision>` in Windows local application data or `~/.local/share` elsewhere. An absolute `STORYWRITER_SEMANTIC_MODEL_DIR` overrides the exact model folder for both installer and app. Searches use the CPU locally without a server. The app keeps verified model weights and up to 49,152 saved-passage vectors in memory until eviction or exit. Repeat pages can also reuse ranked matches for up to eight searches sharing a limit of 65,536 rows. Every lookup checks current text, source permissions and scene rules. **Similar meaning** can reuse a saved chapter while it is open only after verifying the title and every byte of its nonempty text against disk. Questions, selections, conversation history and open drafts stay out of the vector cache. No passage vectors are written to disk. While editing, unchanged passages can borrow matching saved vectors from the same permitted source. Changed passages are scored privately for that request.

Use **Stop search** to cancel a pending search without clearing the query. **Resume search** starts a fresh check of the permitted files.

In an AI preview with additional sources, select **Include matches by meaning** to combine ordinary ranked evidence with related passages. This prepares a new preview. Required pins keep priority. Only permitted sources can supply matched passages or alternate names. If the local model is unavailable, clear the option to review again. Sending reviewed evidence still uses your chosen AI profile.

## Worldbuilding

Worldbuilding entries are editable documents. Use prose notes to describe characters, locations, factions, rules, chronology, and constraints.

Find entries by name or alias in the World sidebar. Check unassigned items if a category is missing. With an entry open, choose **Edit entry details** to change its category, name, summary, status or aliases. Keep an old name as an alias if readers may still encounter it. Review any shared labels before saving. Direct title edits in the notes editor skip this collision review. A name match alone cannot decide who a passage refers to.

Choose **Check usage** in Context to inspect saved chapters. Explicit links record an author choice. Inferred matches come from names and aliases. Check unresolved or ambiguous matches separately. Use the result to open the verified passage. If it changed, refresh the scan. Save draft chapters before checking their latest text.

When characters share a name, use **Unresolved mentions** in the context panel to choose the intended entry. Save the document first. An edited quotation or deleted entry may require a new choice. If repeated names become indistinguishable after a deletion, review the remaining occurrence before assigning it. **Hide suggestion** affects that document's suggestions. To keep a source out of a model request, use **Exclude** in the request preview.

For an optional structured claim, open a world entry and its context panel. Under **World facts**, enter the predicate, value and named source, then choose **Propose fact**. You can attach the last manuscript quote you opened from a result. Check the source before accepting or rejecting the proposal. A changed source needs fresh review. Save or resolve pending edits before deciding.

Fact proposals, timing edits and connection drafts stay in memory while you navigate the open project. A checked source quotation stays attached to the proposal even after you follow a different result. If the saved entry changed, copy the old connection or timing details before discarding the outdated edit. Resolve unfinished fact work before deleting its entry.

An approved fact with a citation shows whether the passage still matches. A changed source calls for review and leaves the decision intact. Before accepting a conflicting proposal, compare the other values and their dates. Use **Withdraw fact** and **Confirm withdrawal** to retire a claim while retaining its source and history. Check any claims that relied on it. For values that applied at different times, correct the dates instead.

On an accepted fact, choose **Edit connections**. Add a character and the year they learned the fact, with an optional order within that year. Add relationships with labels or choose other accepted facts as causes. Choose **Review connections**, compare the changes and use **Save connections**. Missing targets, circular causes or dates that put a cause after its result require correction. Recorded links stay in the project. Selecting one fact for AI review does not add its linked entries to the request.

**Author research** lets you inspect the timeline, including proposals and conflicting records. For a flashback choose **Scene-aware**, enter a year and apply the scene. Add a cutoff order to distinguish events in that year. For example, at order 10, a character can know something learned at 10 but cannot use a fact learned at 20. An unknown order in the cutoff year cannot establish eligibility for a precise cutoff. Leave the cutoff order blank for whole-year comparisons. Validity includes both endpoints. Unknown dates, future or expired records and conflicting claims do not count as established scene facts. With a character list, scene evidence requires a matching viewpoint and a cutoff on or after that character’s learning year. Removing the last character makes the fact unrestricted again. Unrestricted facts do not prove what a character knows. Strict filtering excludes supporting notes and uncertain chapters. Inspect the active document and any prose you allow separately.

In Timeline, use **World-state lanes** to compare up to four entries. Set the year, optional order and viewpoint, then choose **Inspect saved facts**. Confirmed knowledge requires a learning record. An unrestricted claim can be true without the character knowing it. Check the counts for withheld or skipped material before relying on the results. You can change which event a relative event depends on. That dependency by itself establishes no exact date.

To limit supporting evidence in a scene-aware manuscript request, select a viewpoint, apply the scene and choose **Confirmed viewpoint knowledge only**. This option restricts the eligible world facts to those recorded as learned. It excludes supporting notes, other chapters, timeline events and conversation history. Resolve incompatible pins and remove writing guides or reused output. Read the active passage and your question separately for spoilers.

In a scene-aware AI preview that includes eligible world facts, choose **Keep current chapter and included facts only** to drop other chapters, free-form notes and timeline events. Review the new preview before sending. Resolve any conflicting pins. The current chapter itself can still reveal later events.

Open history to inspect an earlier world entry. **Restore complete entry** restores the notes, metadata and facts together. Older revisions offer **Restore notes only** and retain the current metadata and facts. Resolve unsaved changes or a disk conflict before restoring.

## Assistant

For an edit, inspect **Selection and surrounding text** before sending. Strict scene edits start with **Selection only**. The cutoff filters supporting evidence, but a sentence within the current scene may still mention a later event. Changing the date, viewpoint or strict filtering resets the excerpt choice. **Within the selected scene** limits the excerpt at scene breaks. Choose **Selection only** to omit surrounding prose, or explicitly choose **Nearby text across scene breaks** and review again. When the selection spans a break, choose how much to send. For operations using the entire active document, inspect the full text and any warning. Removing supporting sources leaves the active target in scope. Changing scope or scene evidence can require a fresh review.

The Assistant panel can answer questions, request additional documents, and stage edits for review.

Unsent questions stay in memory for the current chapter while this project is open. You can switch tabs or hide the Assistant and come back to the same question. A newly attached passage needs your confirmation or a fresh edit before you reuse that text. If you cancel a request preview, the original question returns unless you have already edited or cleared the field. Closing the project with unsent text asks whether to keep editing or discard the drafts. A crash or restart clears these questions.

Open the model selector to check which profile this chapter will use. You can try chat with an untested profile after reviewing the request. Continuity and structured editing require a successful connection check or a check with warnings. Choose **Check model profile** in Continuity to review the selected profile. Testing is a separate action. A failed or missing selection stays blocked until you address it or explicitly choose a different profile.

- Selected/focused edits use app-owned ranges.
- Broad drafting edits may stage a full-document Markdown replacement.
- The model selector chooses the profile for the current request.
- All AI text changes must be reviewed through inline diff before acceptance. Check the joined text where a replacement meets the surrounding prose. For a flagged join, preview a correction or choose **Accept all as shown** if the spacing or punctuation is intentional. The neighboring text stays local during this check.

Each preview starts with **Current document only**. Choose **Current story**, **Current and selected documents** or **Entire project** to grant broader access. A world note and its facts can be selected separately. Excluding the parent entry also excludes its facts. Check the destination, source names, excerpts, omissions and limits. Following a source from the preview cancels the pending request. Prepare a new preview when ready.

A pin requires a complete source within scope. Resolve a missing, excluded, blank or oversized pin before sending. For optional sources, the app can use a shorter relevant passage. Model follow-ups stay within the approved evidence. Previous messages are available only in whole-project research without exclusions. Approving a request does not accept its edits.

**Allow full-document follow-ups** starts off. With this option enabled the model can request any full document in the displayed catalog during this operation, including open edits, without a second prompt. Check the list and leave this off if the excerpts are enough. Failed, stopped and incomplete questions stay out of future chat context. A retry is a separate request.

**AI idle** means a profile is selected. It does not check the connection. Check the profile in Settings to test it. Work for the same server waits in order in this project window. Switch chapters to see background requests and use **Return** or **Stop** on the appropriate title. A queued request can expire and require approval again. Stopping prevents this app from using a late reply. The server may continue processing it.

### Draft in steps

1. Place the cursor in a chapter and choose **Assistant → Draft in steps**. Write directions or copy a saved beat from this story. Edit the copy freely. Your plan stays unchanged.
2. Choose **Add step** for each part. **Review step 1 at cursor** opens the continuation brief for that step alone. Check the cursor, word limit, scene intent and context. Review the request before sending.
3. Review the insertion separately. Accept, correct or reject it. Reopen **Draft in steps** and mark the step done when ready. You can reopen a completed step. Nothing sends the next request automatically.

The directions and progress belong to this chapter in the current project session. Save lasting plans in the planning workspace before closing the project. Switching tabs keeps pending review decisions with their original draft. If the underlying text or evidence has changed, refresh the review before accepting.

### Get feedback on a passage

Select text and choose **Ask**. Write your question separately. The preview starts with the exact passage. Choose the scene or chapter only if you want to share more. Other documents and chat history stay out of passage questions. Remove unrelated required pins first. If the draft changes or you switch tabs, select the text again or leave Ask mode.

### Choose how the assistant helps

**General chat** can propose edits. Choose **Ask for advice** for feedback or **Explore alternatives** to compare ways forward. Both keep the draft untouched. Try a plot consequence, a scene obstacle or a character’s motivation. If the model returns plain prose, you can still use its answer in a follow-up. Reusing one option or answer shows the excerpt for review and excludes other chat turns. Unrestricted project research can include up to 12 recent eligible turns. Check the history in the preview.

For a draft change, choose **Revise** or select prose and choose **Custom…**. Pick a revision approach, such as tightening dialogue, and add any instructions and scene constraints. For new text, place the caret without a selection and press **Ctrl+Enter** or choose **Continue from cursor**. Set a limit of 1–500 words. A blank chapter works too. Share preceding prose or also include following text only when useful. Check the exact excerpt around the cursor before sending. Moving the caret or changing the draft invalidates the insertion.

Compare the proposed result with the surrounding prose. Review a change separately when it is independent. Changes that overlap, touch or share evidence may require one decision. Use **Accept all** to apply all remaining changes. Review repeated actions and Markdown joins before keeping them. For a short sentence copied exactly from the following prose, **Preview correction** can remove the duplicate from the proposed insertion. Check the revised text before accepting. Undo works in the editor. Save the accepted draft normally.

### Keep writing guides in the project

Expand **Writing guides** in the assistant or writing brief. Create a style, narrator preference, character dialogue guide, constraint, reusable preset or example passage. Save example chapters first. Check up to eight entries for this request. Confirm their text in **Included writing guidance**. If an example changed, update it or remove it. To use another chapter, explicitly allow its source. Scene plans are never attached automatically as writing directions.

### Review story craft offline

Choose **Review story craft**. Review the chapter or current story, optionally track a phrase, and select **Start review**. Open drafts take priority over saved chapters. Check coverage and omissions. Stop finishes the current chapter and lets you resume while the panel stays open. Discard or close to clear the review.

Open a passage to judge whether a repetition is deliberate. Mark an intentional refrain or a resolved thread to set it aside. **Ask about this passage** prepares a question about a verified excerpt. You can edit the question and inspect the scope before anything is sent.

## Continuity

The previous findings stay visible while a new audit is waiting. Cancelling or failing a rerun preserves those findings. Check draft and evidence freshness, and inspect missing sections in a partial result.

Continuity audits compare the active manuscript with the sources you approve. A verified passage means the quotation was located in the source. The model can misinterpret its meaning, even at a High rating. Check the object, speaker and order of events before changing prose. When adding a task to the review queue, choose its priority yourself. It starts at Normal. Existing task priorities stay as saved.

A timeline question marked **Info** can appear when the model mistakes an earlier event for a violation of a later restriction. Inspect both passages. StoryWriter can recognize some English phrases such as “never played again” with explicit years. It also checks some explicit clock times, changes of possession and changes in viewpoint. These checks are limited to English patterns. For example, a gate opening at nine can coexist with a different door staying sealed until noon. StoryWriter withholds suggested changes for claims it downgrades to questions.

An exact match can highlight a passage even when the proposed correction lacks support. A record conflict needs a separate quotation from an approved record field. An internal contradiction needs two distinct, non-overlapping passages. Incomplete evidence leaves the finding available for inspection. Check the meaning of both quotations and the surrounding text before accepting an edit. A proposed replacement needs its changed wording in a separate quotation. This can exclude valid paraphrases and cannot establish which version is true. For an internal conflict, answer **Which account should stand?** before previewing a correction alone or in a group. If the passages describe different times or perspectives, keep both and leave the text unchanged.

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
For a missing citation, one extra model pass can reuse the same approved evidence when the request budget permits. A failed repair leaves the finding available for review.
Both whole and section audits may request more evidence. A repeated, unavailable,
out-of-scope or oversized request can leave a coverage gap. Inspect the coverage
notice and any individual findings before relying on the review. A completed
review can still miss contradictions.

If the model flags two conflicting worldbuilding records, look for a **Warning**
without a proposed edit. StoryWriter checks the quoted values against the loaded
records and the highlighted passage. When it can identify a match, the warning
names the record the draft follows and the one that differs. Review both records
and decide which is authoritative before changing the draft.

## Compile a manuscript

Choose **File → Compile manuscript…** to make a reading copy. Pick a story and format. Under **Chapters**, choose the chapters and their order. Open the scene count beside a chapter to select passages. These choices leave the story outline unchanged.

1. Under **Book details**, check the suggested title. A working name can reveal a spoiler. Enter your public byline, language, rights, dedication and any front or back matter.
2. Under **Layout**, choose numbering, chapter titles and a scene separator. Rich formats also support chapter breaks and typography. Save a named layout to reuse it in this story. Save the details explicitly to keep them for next time.
3. If you have unsaved work, use **Save all** to save open drafts, then review. **Review saved copy** deliberately leaves unsaved changes out. Review again after changing a selected chapter, scene or publication choice.
4. Inspect the preview and any warnings. Choose an existing folder outside the project and a new filename. Publish only when the reading copy is ready. A used name remains protected.

| Format | What to expect |
| --- | --- |
| Markdown or plain text | One UTF-8 book. The preview shows the exact text. Plain text removes emphasis. |
| DOCX | Editable paragraphs, named headings, emphasis, inline code and strikethrough. |
| EPUB | A reflowable book with navigation. Chapter breaks can create separate reading sections. |
| PDF | The actual generated pages. Use the page and zoom controls to inspect running headers, spacing and page breaks. |

Word processors and ebook readers control final pagination. DOCX and EPUB provide styled previews. Review conversion warnings for flattened lists, quotations, code blocks or a preview that exceeds its style limit. PDF and plain text flatten inline code and strikethrough. The built-in PDF renderer uses Libertinus Serif for left-to-right text. If a character or writing direction is unsupported, choose another format such as DOCX. Compilation supports up to 10,000 chapters within a 32 MiB source and metadata budget. A generated file can be up to 32 MiB. Review again after 30 minutes or if the desktop releases an older preview.

Reading copies exclude private scene plans, world records and project history. Compilation removes recognized private metadata and comments and reduces supported links and images to visible labels. Resolve any blocked private markup in the source or publication fields, then refresh the preview. Check the proposed public filename separately. Check the reading copy for unsupported formatting, local references and any private material typed into the prose. Images and linked files are not bundled. Keep the originals.

## Exchange editable files

**File → Export project content…** writes one new folder. Choose an existing parent outside the project and a new folder name. Review the stories and chapters. **World entries** starts off each time. Enabling it can disclose private summaries and notes. Editable Markdown keeps source comments and front matter. Check the proposed inventory before choosing **Export content**. Share only the new package with an intended collaborator. Use **Back up or restore…** to preserve private project history.

**File → Import clean files…** accepts Markdown, UTF-8 text, DOCX, folders and editable packages. To import a package choose its folder or manifest and the kind of content to import. Repeat for world entries if needed. A loose Markdown file can use its first heading as a title. Plain text and ordinary Word paragraphs preserve a leading hash as text. DOCX import covers visible paragraphs, standard headings and direct bold and italic. Table rows become lines of text with pipe-separated cells. Nested tables and merged layouts are omitted. Review visibility warnings for hidden text and unresolved styles. Inspect conversion notices for notes, comments, revisions, images and layout.

Choose the target story or world category. To divide a manuscript, choose **By heading**, **Numbered chapters** or a **Custom delimiter** on its own line. Review order, titles and text. Exclude or merge proposals as needed. A repeated or previously committed item requires **Create another copy**. Confirm **Import files** to create new items. Your writing tab stays open.

Import review accepts up to 2,000 files and folders across 24 levels, with up to 2,000 proposed items, normally 16 MiB per source and 48 MiB each for total input and proposed text. Large editable exports automatically use numbered **Part** folders. Import one numbered folder at a time in order. Each part has its own manifest. For a single large chapter or note, export can split the body into ordered chunks. Keep these files together and unchanged. Import the package by folder or manifest so StoryWriter can verify and join them. For a larger loose UTF-8 Markdown or text file, choose **Split by size**. Each chapter holds up to 16 MiB. Splits prefer paragraph or line breaks and preserve the text, including line endings, after any leading byte order mark. Review the resulting chapter boundaries. The source and the proposed chapters with metadata must still fit their respective 48 MiB budgets. If the complete item exceeds the review budget, export preserves it with a warning. Split that source or reduce its metadata before reimporting. Save text as UTF-8 before retrying an encoding error.

**After an interruption**, reopen the same project and review the same sources and destination. Leave completed items unchecked to resume. Review changed sections and ambiguous copies individually. A changed source requires a new review, even if only its last section changed. Earlier items may already be saved. If an export is interrupted, verify the requested name before retrying. A forced exit can leave a private temporary sibling beginning with `.storywriter-copy-` or `.storywriter-`. For an editable export, choose **Review interrupted exports** and select the original parent folder. Check the listed folder and size, then choose **Review removal** and **Delete temporary files** only if you intend to discard that temporary copy. Active, altered or unrecognized folders may require manual inspection. Keep the parent folder private. Share only a completed output and inspect abandoned temporary data before removing it.

## Review a manuscript

Open **Editorial workspace** from the feather icon, Story menu or command palette. The notebook, queue, reader feedback, milestones and readiness checks work offline. Save a form before changing panels. Its unsubmitted fields are temporary.

1. **Mark a passage.** Select chapter text and create a note, highlight, bookmark or comment in **Notebook**. Marks appear while the workspace is open and the text matches the reviewed version. If you edit the chapter, check the original quote before reattaching it. Even a single remaining match can be the wrong occurrence.
2. **Plan a pass.** Create a pass such as "Dialogue", link tasks, and filter them by chapter, priority, category, status or date. Resolve or reopen work as you go. A pass counts linked work across filters.
3. **Collect decisions.** Use **Review queue** to find work from different stories. Add a craft observation or continuity finding explicitly, or choose **Save as task** on a proposed change. Rejecting the change leaves the task in place. The task cannot apply the suggestion. Earlier plans remain available with their original evidence limits. Ask for advice only when you want to send the reviewed context to your configured model.
4. **Read outside comments.** In **Reader feedback**, choose the saved chapter and preview one UTF-8 text note, a JSON file or classic Word comments. Check the rows you want, then choose **Add selected notes**. Review repeated or missing quotes as chapter notes. A changed file, chapter or notebook may require another preview. Ordinary document import does not collect these comments.
5. **Compare versions.** Save the chapters you want to keep before creating a named milestone. Compare chapter order, additions, removals and text against the saved story. For a clean existing chapter, review the proposed prose replacement and accept or reject it. You can undo acceptance in the editor. Normal saving and autosave still apply. The comparison cannot recreate a missing chapter or revert titles, order, worldbuilding or the notebook.
6. **Check readiness.** Inspect current drafts under **Readiness & activity**. Choose which checks to show for placeholders, empty prose, unfinished chapters and outstanding review work. Snapshot counts reflect saved history. Autosaves can share one snapshot, so counts do not measure hours worked or words written. Compilation checks use selected saved chapters and can flag text outside a chosen scene. Inspect the actual compilation preview before publishing.

A minimal feedback file looks like this. The quote, reviewer and date are optional.

```json
{"reviewer":"Lee","notes":[{"note":"Who made this promise?","quote":"Only once.","date":"2026-01-01"}]}
```

Keep backups private. They include the notebook and milestone copies. Manuscript exports omit those files, but anything typed into the chapter itself can be published, including bracketed reminders.

## Plan a story

Open **Narrative planning** from the book icon, Story menu or command palette. Choose the story at the top. The workspace reads saved scenes. Save a changed chapter before linking or moving it. **Refresh planning** reads external changes. If another writer has saved a different plan, keep a copy of your unsaved notes before refreshing.

### Follow a promise across scenes

1. In **Storyboard**, choose **Plan a scene** to record an idea before drafting. On an existing written scene without a stable identity, choose **Assign scene ID**, inspect the proposal and save. Use the story outline's **Details** to attach an unwritten plan to its matching scene.
2. In **Story & arcs**, use **Story overview** for conflict, themes, stakes and possible endings. The logline comes from Story metadata. Choose **New thread**, describe the promise and add a beat for each setup, clue or payoff. Choose **Link scene** to connect one or more scenes. Save the thread.
3. Create plots, subplots and character arcs the same way. An arc can reference a world entry. **Requires first** makes a prerequisite and disallows cycles. **Thematic link** records a connection without prescribing order. Several beats can refer to the same scene. Additional books can share a track.
4. Mark work planned or observed and decide whether the thread is open, partial, resolved, deliberately open or abandoned. A similar word in another scene cannot make this decision. **Create revision task** saves an independent copy in the editorial notebook. It does not update automatically when the plan changes.
5. For an optional structure, create a framework. Choose beats from Three-act, Journey, Seven-point or your own custom list. Edit the resulting copy freely. Removing the framework leaves prose intact. Remove incoming links before deleting a referenced beat.

### Compare two orders

**Storyboard** shows manuscript order alongside world time. Drag a grip or choose **Move** and a destination. Check both the prose and plan changes before saving. **Edit date** changes the scene's time without moving its text. Unknown dates and missing events remain visible. An offset from an exact event inherits its within-year order unless you set an override.

Use **Scene history** to review an undo while the affected chapters still match. A move preserves the scene identity. Merging keeps the first identity. If evidence becomes ambiguous, inspect the original in the outline and deliberately unlink and relink the appropriate beat. Undoing an assignment and assigning it again can give the scene a different identity.

Deleting a timeline event shows affected references. An ID-based reference stays unresolved after deletion, even if you create another event with the same title. Repair legacy title-based story anchors and dependent events first. If a newer edit conflicts with your draft, refresh the timeline and compare before retrying.

### Check coverage and relationships

**Insights** measures saved scene lengths, POV, participation, gaps and plot coverage. Missing tags are unknown. A name in the prose alone never counts as a participant. Check the omissions before interpreting totals. **Load relationships** shows directed links with source facts. Leave the year blank for author research, or choose an inclusive cutoff, optional order and viewpoint. An arrow does not imply the inverse relationship.

### Check what readers know

In **Series & readers**, create a series and arrange books in reading order. A prequel may be read last. Add a release at an identified written scene and type exactly what a reader may learn. A linked fact helps check eligibility. Its private wording is never copied automatically. Review the series before saving. Verify release points again after rearranging books or scenes.

In **Reader view**, choose a book, chapter and scene. Search covers only explicitly released words through that position. The ordinary editor and project search still provide author access. This view is a planning aid for the author and does not create a redacted edition or a separate user account.

**Review advice** previews one release, its instructions and the active model destination. Only **Approve and send** contacts the model. The request excludes the active manuscript, world notes, pins and chat history. A response cannot edit the project. Check what you typed into the release itself for spoilers. Return to author view and repair unavailable sources before retrying a blocked check.
