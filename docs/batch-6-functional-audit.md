# Batch 6 functional audit

These observations use synthetic projects on one Windows machine. The desktop checks used a production frontend and a debug Rust backend. Timings are samples for comparison, not release thresholds. Live model checks and forced exits are separate from the automated suite.

## 6C · Continuity review

Finding two passages and choosing a correction are separate decisions. Review shows neighboring text and requires an author choice for an internal contradiction before either individual or grouped preview. The changed phrase must occur in independent evidence. This conservative check can reject a sound paraphrase or admit misleading words quoted out of context.

Seven direct checks with local Gemma 4 included an unsupported password correction and an ownership example. Review blocked unsupported wording. The model still flagged a flashback incorrectly but supplied no edit. A separate 16-scene, 3,315-word audit finished every section and located the opening and closing evidence. Keep chronology and ownership controls when changing prompts. Do not treat complete coverage as proof of accuracy.

## 6D · Private draft recovery

The private timer targets 450 ms after typing pauses and one second during continuous typing, increasing to two seconds at 500,000 UTF-16 units. An in-flight write can defer the next one. Leaving the editor requests a checkpoint. Manual project saves remain manual.

In four forced process exits during continuous input, both short drafts retained exact prefixes of the 439 added characters (391 and 439). Two drafts starting at 1,039,519 characters retained 335 and 407 added characters. The earlier short run retained 255. Timing varied across runs. These checks demonstrate a remaining loss window and do not simulate physical power failure.

## 6B · Similarity search

With Potion and 40,000 synthetic sentences, a one-word change reused 39,999 saved passage vectors and required two draft encodings. Three draft requests took 272–389 ms compared with 1.12–1.32 seconds in the audit. Ranking matched the saved reference after committing the edit. Saved-vector reuse requires matching source identity, context and passage text. A draft cache miss stays local to that request. Cold searches and changed queries can still be expensive.

## 6E · Project reads and exchange

Bounded parallel reads preserve input order. Stop and resume start a fresh search without presenting a partial scan as complete. The same fixture sizes gave the following results on newly written projects.

| Chapters / entries | Open | First exact search before | First exact search after | Repeat after |
| --- | ---: | ---: | ---: | ---: |
| 100 / 1,000 | 2.13 s | 7.56 s | 1.78 s | 211 ms |
| 300 / 3,000 | 6.03 s | 20.08 s | 5.77 s | 579 ms |

Filesystem caching and system load affect these comparisons. Both exact queries returned three matches per project.

A 16,777,236-byte loose file needed explicit splitting. Joining the two reopened chapters reproduced every byte, including mixed line endings, trailing spaces and an emoji at the boundary. Review still has a 48 MiB aggregate budget. An altered package chunk was rejected. After killing an editable export during staging, reviewed cleanup removed three verified temporary files. A retry produced the final manifest. Older unregistered folders require manual inspection.

## 6A · Editor responsiveness

After five warm-up keys, 70 keys per native case gave two-frame p95 values of 11 ms for 10,000 words, 24 and 26 ms for repeated 200,000-word paragraph runs and 17 ms for a single line. No long tasks were observed during those windows. This measures frame callbacks, not physical display latency.

In 21 browser runs with 500 entries and a simulated desktop bridge, median run p95 was 49.8 ms for ordinary CRLF and 71.4 ms for dense multiline aliases. The worst sample reached 100.6 ms. The benchmark now records input delay, frame gaps, long tasks and checkpoint starts separately. It cannot measure native disk latency. These results support retaining the existing editor renderer.
