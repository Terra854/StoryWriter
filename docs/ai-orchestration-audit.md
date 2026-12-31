# AI orchestration and long-form writing audit

## Reproduction and evidence

Reviewed the author-facing path at 12429bd from composer, selection and planning through permission, rendering, inference, staged edits and cancellation. A desktop rehearsal used a disposable short chapter and one confirmed fact. With the local profile limited to 8,192 tokens, the preview permitted approval. The final check stopped the call at a deficit of 5,686 estimated tokens. Provider counters did not move. With the server's 32,768-token window the same question received an answer supported by the one approved fact. This is a preview discrepancy. It does not measure actual token demand.

## Findings before implementation

| Priority | Surface | Evidence and consequence |
| --- | --- | --- |
| P0 | Rendered budget | `disclosure.rs` counted inputs and excerpts, while `assistant_chat.rs` added the system policy, catalog, formatting and guidance. The General system instructions alone were about 12,000 UTF-8 bytes. The fallback estimator charges one unit per byte plus overhead. |
| P0 | Approved context | `memory_scope.rs` retained caller context documents and `context_assembly.rs` could subsequently add whole bodies. The normal shell filters active pins, but command admission needs an independent check. |
| P0 | Follow-up retrieval | `assistant_chat.rs` could fall through to staged actions after a refused or repeated request. Catalog permission was coupled to broad scope. A request for more information must not double as a proposal. |
| P0 | History | `assistant-chat.tsx` appended an ordinary user turn before approval. Removing just the assistant error in `assistant-chat.store.ts` left failed prompts available for later unrestricted research. |
| P0 | Long rewrites | `assistant_rewrite_decomposition.rs` compared UTF-16 coordinates to scalar counts, then recovered original text by matching a string. Repeated passages and emoji can invalidate correct sections. Free-text recovery also accepted some refusals as prose. |
| P1 | Review | Two consecutive replacements of different sentences with the same long sentence produced no repetition warning. `replacement-joins.repetition.ts` saw only the untouched neighbors. A single shell proposal was cleared on navigation. Older message actions could still hold rejected work. |
| P1 | Scheduling | `ai-operation.ts` reserved a document but allowed concurrent sends on other tabs. Only the active tab displayed progress. Local inference can be single-slot, making concurrent deadlines and stop ownership difficult to understand. |
| P1 | Continuity | `StoryWriterUI.tsx` destroyed the last audit and inline review before the next request had been approved. One shared loading key obscured concurrent checks. |
| P1 | Long-form authoring | The author can request a single continuation up to 500 words. `writing-brief.tsx` lost the directions on dismissal. Private planned beats had no author-selected handoff. The synthetic stress generator writes test projects and cannot serve as the authoring path. |
| P2 | Model status | The desktop reported AI offline while a local model delivered a successful answer. The label reflected historical capability status rather than operation state. |

## Boundaries

Keep the project format unchanged. Preserve the distinction between a private plan, a brief explicitly chosen for this call, a proposal, and accepted manuscript text. Stop or expiry must never start another request. Enforce disclosure independently in native code. Do not automatically regenerate other chapters, trust model offsets, treat a model response as canon or infer that cancellation stopped a remote server.

A future request can grow with additional evidence, a repair, or prior generated text. Check the final rendered budget at every dispatch. Offline tests prove control flow, not creative quality. Long-form stress metrics require separate interpretation and are not evidence of manuscript continuity.

## Verification and remaining limits

- Repeated the small-window rehearsal on an isolated desktop profile. At 8,192 the review identified 12,168 estimated instruction tokens, disabled approval and left provider counters unchanged. At 32,768 the answer identified the approved color, cited the fact and left the chapter unchanged. These are conservative estimates for this configuration.
- Prepared two private steps and reviewed one. Only its directions appeared in the preview. The local Gemma 4 model returned an insertion. Rejection preserved the file and both steps remained open until an explicit completion action.
- Switching chapters with a request running at 800 × 600 exposed a floating panel over the composer. The background list now has its own row. The browser regression clicks both Ask and Stop and checks that a queued chapter never dispatches.
- A source-size card uses rough character counts before a prompt exists. Check the approval dialog for the selected route and actual source permissions. Direct chat and the first section plan include the rendered instructions. Later requests still depend on generated text. Other workflows can still hit transport limits.
- Full-document follow-ups require a separate opt-in. The catalog is bounded by 12 sources and at most 2 KiB of metadata. Broad rewrites have a 62-section ceiling. Refusal detection is heuristic and may reject legitimate first-person text or miss an indirect refusal. Read every proposed change.
- Queue ownership is local to this project window. Another window in the same process can receive a busy response. Other processes and unrelated hostnames for the same server can still overlap. A provider can continue after a local stop.
