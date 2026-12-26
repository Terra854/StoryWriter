# StoryWriter AI harness audit

Reviewed 2026-12-27 against commit `36ba90b`. This is an offline engineering
audit of the author-facing workflows and the separate diagnostic runner.
It does not measure a particular model's prose quality, latency or cost.

## Decision

Upgrade the harness before adding story memory or tuning prompts. Start with
trustworthy measurements, bounded requests and correct completion handling.
Keep the author review interface. Treat save safety as a parallel release
requirement for any change that applies edits.

The strongest evidence is reproducible without a model. A stress run with
an invalid service address reported full success. The capability detector
accepted a negative response. The context planner admitted almost ten times
its budget. The completion parser accepted two forms of unfinished prose.
These are independent problems, so changing the model cannot fix them.

## Evidence and scope

**Observed** means a temporary offline Rust probe exercised the production
function. **Inspected** means a source path establishes the behavior. Effects
on specific servers and authors are risks unless explicitly reproduced.
Source references below use line numbers from the reviewed commit. Rust
paths are relative to `src-tauri/src/services/` unless otherwise specified.

| Offline probe | Observed result | Required regression result |
| --- | --- | --- |
| Run the long-form service fixture with two chapters, a 360-word cap and address `invalid-address` | `completed`, structured success 1.0, no warnings | Fixture mode explicitly labeled, zero model calls, rate unavailable. In endpoint mode fail before dispatch. |
| Parse `{"structured_output":false,"context_limit_observed":999999}` with configured limit 4096 | One valid trial and observed limit 999999 | Distinguish valid JSON from reported support. Preserve 4096 and mark capacity unverified. |
| Pass one complete SSE data event with delta text `unfinished`, then EOF without terminal evidence | Parser returned `Ok("unfinished")` | Mark incomplete or unknown and withhold editable output. |
| Parse a JSON completion containing `unfinished` and finish reason `length` | Parser returned `Ok("unfinished")` | Surface truncation and preserve the original text. |
| Assemble an open chapter containing `"word "` repeated 1,000 times with limit 128 | Estimated input 1,251, zero truncated items, successful plan | Report overflow or choose a bounded route before dispatch. |

The parser observations concern transport acceptance. They do not establish
that an incomplete edit bypassed downstream validation or changed a file.
The token count is StoryWriter's estimate, not a provider measurement.

## How a request moves through the application

1. `src/App.tsx:1264–1384` attaches open editor snapshots. These are local
   inputs to Rust. A snapshot being available does not mean its body is sent.
2. `ai_harness/assistant_chat.rs:230–310,1060–1077` resolves the profile,
   branches between conversational, semantic and decomposed workflows, and
   builds context. Selection edits and continuity use separate entry points.
3. `ai_harness/context_assembly.rs:82–106` resolves the active document,
   reads world entries and workspace metadata, then selects candidates.
   Chat can request additional catalog documents on subsequent passes.
4. `ai_harness/instruction_packs.rs:11–63` embeds workflow prompts.
   The workflow adds instructions, history and document text. Actual HTTP
   work lives in `model_connection_profiles.rs:396–743`, despite the
   separate `model_client.rs` containing only basic profile validation.
5. Workflow parsers recover structured output, validate proposed ranges and
   sometimes request repairs. The UI stages edits and checks text again
   before applying them. Diagnostic generation follows a separate path.

## Findings in upgrade order

### 1. Correct the benchmark before comparing models — observed, high

`stress_runner/long_form_generation.rs:204,258–263,349–391,785–815` generates
repeated seeded paragraphs regardless of address. Only an empty address
triggers the deterministic-prose warning. Structured success is fixed at
1.0. The report records a profile and route without demonstrating inference.
The external-agent wrapper delegates long-form work to this same service
(`external_agent.rs:339`). This finding concerns the runner. Interactive
chat does have a real HTTP path.

Keep this fast fixture generator for project creation, file I/O, artifact
shape and scale tests. Separate fixture, replay and explicitly requested
endpoint runs. Record actual request, response, retry, repair and failure
counts. Compute strict first-pass success separately from recovered success.
Use an unavailable value for zero attempts. Compare reports only when mode,
scenario, prompt revision and scoring policy are compatible.

### 2. Enforce one request budget across all paths — observed, high

`ai_harness/context_assembly.rs:377–403` and
`continuity/continuity_audit.rs:675–699` include every resolved candidate and
leave exclusion and truncation lists empty. Chat limits conversation history
separately, then updates an estimate after composing the prompt
(`assistant_chat.rs:1263–1267,2252–2308`). Selection accepts an unused
`_context_limit` at `selection_edit.rs:233`. Broad Markdown output alone
requests at least 8,192 tokens, even for a 4,096-token profile
(`model_connection_profiles.rs:72,574–576`).

Check the final serialized messages on **every** pass, including system
instructions, catalog, history, attachments, repair instructions, output
reserve and framing margin. Estimate conservatively when the tokenizer is
unknown. Give required text and pins explicit priority. Where they cannot
fit, explain the excess and offer splitting or a narrower scope. Never
silently discard pins. Record skipped candidates and actual usage where
available. Test small windows, non-English prose, repeated retrieval and
oversized single scenes.

### 3. Make decomposition reduce input size — inspected, high

The rewrite pipeline has real analysis, planning, blueprint and section
phases. However, each request also inserts the entire active document,
ledger, candidates and catalog (`ai_harness/assistant_rewrite_decomposition.rs:
778–849`). This may ease output pressure while retaining input overflow
and repeatedly transmitting the manuscript.

Continuity counts detected sections, records a bounded-target label and
emits phase events. Both routes still use the same full-document builder
and retrieval/repair loop (`continuity/continuity_audit.rs:80–157,260–280,
719–766,2018–2025`). A phase label cannot establish section coverage.
Routing uses fixed size signals and the decomposition flag, with no fit
calculation against the actual profile window (`large_task_routing.rs:92–140`).

Use stable section IDs and source offsets, a bounded shared summary, local
evidence and explicit neighboring overlap. Aggregate findings by source
and deduplicate overlap. Keep whole-document input when it fits. For a
three-section fixture over budget, capture outgoing bodies and assert each
fits, sees its target exactly once outside overlap, and reports any missing
section. Include a contradiction spanning sections one and three.

### 4. Preserve transport completion and cancellation — observed and inspected, high

`ai_harness/model_connection_profiles.rs:630–743` converts each byte chunk
with lossy UTF-8 decoding, buffers the response and only then parses SSE.
A character split across chunks can be corrupted. The parser extracts text
without returning the finish reason, usage or terminal state. Existing
streaming and JSON-format fallback is useful but can multiply calls.

The Stop UI suppresses late results through local flags
(`src/features/ai/assistant-chat.tsx:368–375,425–464` and
`src/app/StoryWriterUI.tsx:6339–6367`). The Tauri command forwards progress
without a corresponding cancellation operation
(`src-tauri/src/cmd/ai_harness_assistant_chat.rs:17–29`). A stopped request
can continue consuming resources or making follow-up calls.

Return text with completion status, attempt metadata and usage. Decode bytes
across chunk boundaries, bound buffered data and support provider-specific
terminal evidence. Add a request ID, shared deadline, total attempt cap and
cancellation propagated through HTTP, retrieval, repairs and section loops.
Test every split of an emoji, early EOF, length stops, rejected format,
cancellation during retry and late events from an earlier request. Stopping
locally cannot guarantee that a remote provider stops billing.

### 5. Keep capability probes advisory and make endpoint choice visible — observed and inspected, high

`ai_harness/model_capability_detection.rs:63–75,115–132,205–236` asks the
model for a number near the configured context limit, accepts its answer,
and writes it to the profile. The trial checks field presence. It does not
measure usable context capacity. The probe demonstrates one response,
not long-form reliability.

Chat honors an explicit profile ID. Selection and continuity resolve the
globally active profile (`selection_edit.rs:77` and
`continuity/continuity_audit.rs:75`). A per-chat override therefore does
not govern those operations. The analysis temperature is editable at
`src/features/ai/model-connection-profiles.tsx:378`, while the deterministic
audit path fixes it at zero (`model_connection_profiles.rs:119–127`).

Keep configured limits separate from declared and measured capabilities.
Show the effective profile, destination and overrides before each operation.
Test with two fake profiles and assert which one receives each request.
Make deterministic overrides explicit. Never silently switch endpoints.

### 6. Minimize retained text and credentials — inspected, high

The serialized profile includes `api_key` in application data
(`src-tauri/src/models/model_profile.rs:31`,
`ai_harness/model_connection_profiles.rs:859,1024–1033`). This is separate
from the project folder. Recovery traces can contain the complete raw model
response in project-local `ai/traces/response-recovery.jsonl`
(`response_recovery.rs:97–106`, `assistant_chat.rs:3887–3899`). A response
can repeat manuscript text. The writer ignores trace-write errors.

Chat sends a project catalog including titles and identifiers. Retrieval
checks catalog membership, the active target and duplicates, then adds new
requests without a per-call disclosure decision
(`assistant_chat.rs:1196–1206,2485–2518,2689–2750`). This fits the documented
retrieval design but authors may want a narrower scope for hosted profiles.

Use OS credential references with verified migration and a memory-only
fallback. Return only credential presence to the UI. Default to metadata-only
diagnostics with opt-in raw capture, retention controls and a clear purge
action. Apply an author-selected scope to both catalog and retrieval.
Use synthetic sentinel strings to check profile JSON, traces, exports and
outgoing bodies. Verify excluded titles never enter the catalog.

### 7. Separate hard edit constraints from prose advice — inspected, medium

`ai_harness/assistant_chat.rs:942–976,1976–2043` can spend a repair attempt
on prose heuristics, then mark remaining concerns for review. The injury
rule can flag “The economy recovered.” Relationship inference and dialogue
counts also depend on language and genre. These are signals, not reliable
proof of a broken story. A repair may change an otherwise valid draft.

Keep structural checks for wrong targets, empty replacements, mismatched
source text, overlapping edits and incomplete output. Make style advice
optional, with evidence and an explicit repair action. Label unstructured
continuity summaries as unverified and retain their existing no-edit behavior
(`continuity/continuity_audit.rs:247–258,1353–1381`). Test metaphor,
non-English text, intentional repetition, quiet scenes and flashbacks.

Selection validation accepts a nonempty increasing range without comparing
it to the loaded content (`selection_edit.rs:589–597`). Validate against
the original editor snapshot before dispatch, use consistent UTF-16 offsets
at the editor boundary and retain the UI's later stale-text check.

### 8. Remove scoring bias and implement real resume — inspected, medium

`stress_runner/story_quality.rs:393–431` estimates voice, pacing and
character consistency from surface features such as word variety, dialogue
and keyword hits. Keep these as descriptive diagnostics. In
`context_refinement.rs:309–358`, refinement can reduce the number of planted
contradictions and adds 0.05 per adjustment to the adjusted score. Changes
in score therefore mix scenario difficulty, bonuses and actual output.

Freeze the input and expected evidence for comparisons. Track seeded issue
precision and recall, unsupported findings, edit validity, unchanged spans,
completion, retries and token use. An identical output must earn an identical
score for a fixed scenario, regardless of adjustment count. Use blinded
author preference for claims about prose quality.

`stress_runner/batch.rs:117–137` reads the report and returns completed or
resumable. It does not execute pending work. Label it a status inspection
until continuation exists. Test interruption after a completed section,
restart from a durable checkpoint, unchanged completed files and refusal
to combine incompatible prompt or scenario versions.

### 9. Exercise the same workflow in tests and production — inspected, high

Mock response contents can decide whether semantic-contract and blueprint
phases run (`ai_harness/assistant_rewrite_decomposition.rs:281–287,584`).
An incomplete fixture can skip the behavior it is meant to test. Move the
fake boundary to transport, choose phases from inputs and profile only, and
fail on missing or unused recorded responses. Capture prompt revision,
workflow, phase, selected context IDs and attempt outcomes without raw text.

The npm harness script filters test names by `stress_runner`. None of the
223 executed Rust test names contained that string. Select explicit Cargo
targets and reject an empty selection. Keep separate tests for direct,
decomposed, recovered, rejected, partial and cancelled outcomes.

## Preserve during refactoring

- Open unsaved snapshots, including deliberately blank documents, take
  priority over stale disk text. Preserve catalog validation and deduplication.
- Keep the author approval boundary, unique-text relocation, overlapping
  hunk rejection and review-time matching in
  `src/features/ai/selection-ai-actions.store.ts:119–211` and
  `src/app/StoryWriterUI.tsx:7196–7229`.
- Retain provider-neutral instruction packs, structured recovery warnings,
  bounded repair attempts, profile overrides and diagnostic fixtures.
  Record the exact assembled prompt revision, including Rust additions.
- Keep project data local and the project format at 1.0.0. No new knowledge
  database or mandatory hosted service is needed for these changes.

## Recommended delivery sequence

| Order | Independently releasable work | Exit evidence |
| --- | --- | --- |
| 1 | Correct fixture labels, metrics, probe persistence and test selection | Invalid endpoint cannot earn model success. Negative probe preserves settings. Named suites run nonzero tests. |
| 2 | Separate transport from profile storage, add completion state, cancellation and privacy controls | Split-byte, truncated, stopped, wrong-profile and sensitive-data fixtures pass. |
| 3 | Introduce shared budget checks and bounded rewrite and audit sections | Every captured request fits its declared window. Missing coverage is reported. |
| 4 | Align replay with production, remove scoring bonuses, implement resumable runs | Same phase sequence, stable scores and verified restart after interruption. |
| 5 | Evaluate prompt changes and story retrieval on the corrected baseline | Measurable gains on held-out synthetic cases and explicit author review of prose samples. |

## Verification record

Ran `npm ci --no-audit --no-fund` and
`npm run test:unit -- src/features/ai src/features/context src/features/continuity`.
All 68 tests in 22 frontend files passed. Rust passed 223 tests across the
library and 21 integration targets. A parallel link ran out of memory on
Windows. Serial compilation succeeded. Reproduce with PowerShell from the
repository root.

~~~powershell
$targets = @(
  'ai_harness_instruction', 'assistant_chat', 'context_assembly',
  'context_suggestions_budget', 'context', 'continuity_audit',
  'inline_continuity_warnings', 'long_form_generation_harness',
  'model_capability_detection', 'model_connection_profiles',
  'model_neutral_output_contracts', 'pin_context_entries',
  'prompt_library_management', 'rewrite_selection', 'stress_batch',
  'stress_context_refinement', 'external_agent_entry_points',
  'harness_observability', 'profile_routed_decomposition',
  'story_quality_evaluation', 'tool_action_parsing'
)
$targetArgs = foreach ($name in $targets) { '--test'; "${name}_tests" }
cargo test --locked --manifest-path src-tauri/Cargo.toml -j 1 --lib --no-fail-fast @targetArgs
~~~

The temporary characterization probe was removed and is excluded from the
counts. Its inputs and outputs are recorded above. No live endpoint, private
project, full release gate or native desktop session was used. Latency,
provider compatibility and literary quality remain unmeasured.
