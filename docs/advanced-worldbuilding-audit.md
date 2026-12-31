# Worldbuilding and knowledge audit

## Scope and method

Traced the desktop commands, workspace projections and author controls at ad0c5cc, including saved versions, open overlays and provider eligibility. The scenarios below identify pre-change behavior and reproducible checks. Use a disposable project with two equally named characters, two stories with the same chapter ID, an uncertain event and two overlapping claims. Never use an author's only copy.

## Priorities

| Priority | Surface | Reproduction and evidence | Required outcome |
| --- | --- | --- | --- |
| P0 | Fact ownership | Point a request at a copy carrying the same ID and file versions. The review command in `cmd/world_store_edit_world_entries.rs` took a path and version without the opened root. | Verify project identity and resolved location on reads and decisions, including cause sources. |
| P0 | Categories and deletion | Save a stale category list after a rename, or edit an entry while the delete prompt is open. The services in `world_store` read the current version only at submission. | Tie the operation to the version reviewed and reject ambiguous identities. Preserve recoverable trash. |
| P0 | Unfinished work | Leave the context panel halfway through a fact proposal, or follow another quotation. `world-fact-review.tsx` stored fields in the DOM and used the latest quotation at submission. | Keep private inputs in the current project session. Pin the reviewed quotation and guard late completions. |
| P1 | Entry identity | Create an entry, then change its aliases or category. The shell's Edit action only opened prose. | Expose reviewed metadata editing, preserve unedited notes and claims, and identify name collisions. |
| P1 | Evidence | Change a cited passage after acceptance. `verify_provenance` only ran on proposal and acceptance. A second conflicting accepted claim can immediately dispute both. | Show support independently from authority, preview collisions and allow explicit retirement with history. |
| P1 | Chronology | Open an undated approximate event and save its title. The timeline substituted the viewed year. Relative parents were retained but could not be selected. | Preserve uncertainty and let authors set and correct relative dependencies. |
| P1 | Viewpoint knowledge | Ask which facts a character knows at a particular scene. The timeline displayed an unavailable lane and legacy state reads omitted viewpoint and order. | Provide a bounded, saved-source view using shared eligibility, with known, unconfirmed and withheld information clearly distinguished. |
| P1 | Discovery | Open a note while searching its summary. `search/memory.rs` suppressed saved summaries when any overlay existed. Context usage only counted up to eight explicit linked chapters. | Keep saved metadata searchable and provide navigable, qualified evidence with honest coverage. |
| P1 | Navigation | Open A then B and complete the first read last. `App.tsx` accepted any reply for the current project. | Respect the latest target and leave newer drafts intact. |
| P0 | Calendar | `calendar_configuration.rs` wrote defaults on read and overwrote a changed calendar on save. | Read without mutation and check the reviewed owner and calendar before publishing. |
| P1 | AI evidence | Selection edits could rank hints from outside the excerpt. Ordinary scene filtering includes unrestricted facts even without recorded knowledge. | Limit hints to approved text and allow confirmed knowledge only. Preserve strict title redaction. |

## Boundaries and follow-up

Approval of a claim is an author decision. A missing citation calls for review and does not silently change that decision. Character knowledge, author research, reader releases and permission to disclose to a model are separate. Neither navigation nor a relationship grants new access.

The audit also found opportunities beyond this pass. Whole-entry fact groups can include several eligible siblings. Broader permissions can grant later access to a document body and the complete catalog can exceed a small prompt budget. Orchestration work should address these boundaries before expanding follow-ups. Persistent secrecy labels would require coverage of every retrieval and export path. Further work includes per-occurrence remapping of previously verified links, recovery of malformed record files, and full reverse dependency review for changes to causes. Keep originals before manual file repairs.
