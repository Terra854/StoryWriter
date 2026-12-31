# Editor scheduling and scene parsing

## Reproduce the offline comparison

Run on a quiet machine with the Chrome executable configured as in the smoke suite.
The production preview uses port 14345. In PowerShell run

```powershell
$env:STORYWRITER_EDITOR_SCHEDULING = 'paired'
npm run bench:editor
$env:STORYWRITER_EDITOR_SCHEDULING = 'trace'
npx playwright test --config playwright.performance.config.ts
Remove-Item Env:STORYWRITER_EDITOR_SCHEDULING
npx vitest bench --run tests/performance/editor-scene-scan.bench.ts
```

Each browser run writes a timing-only `scheduling.json` under its Playwright output
directory. Keep the first set outside the repo before running the second command, since
Playwright clears its output directory. Leave the variable unset for the normal editor
benchmark. Set `STORYWRITER_EDITOR_KEYS` to 1–1,000 for a different sample size.

The three modes share a synthetic 200,000-word CRLF chapter, 2,000 separators and a
500-entry fixture. The minimal control mounts CodeMirror without application extensions.
The full workspace renders dense entity matches, with a verified highlight in editorial
mode. Each of three fresh pages per mode types five warm-ups and 300 measured characters
at the end. The control checks the exact serialized text. The shell checks the entire
final private draft and Ctrl+S payload, including line endings, against the original
plus all 305 characters. The simulated bridge cannot measure IPC or disk latency.

## What the numbers show

Windows, Core i9-14900HX, Chrome 159, Node 22.14. Three unprofiled runs per mode against
the production frontend at `4364ef0` and the same sources with only the scene scan changed.
Ranges below cover each run's 95th percentile in milliseconds.

| Mode             | Key capture to first callback | Key capture to second callback | Gaps over 100 ms |
| ---------------- | ----------------------------: | -----------------------------: | ---------------: |
| Minimal          |                       3.4–4.7 |                       9.4–10.6 |          0 / 900 |
| Workspace before |                     32.9–38.2 |                      36.4–43.2 |          3 / 900 |
| Editorial before |                     27.6–34.1 |                      28.6–36.5 |          1 / 900 |
| Workspace after  |                     22.9–56.3 |                      27.0–69.5 |         13 / 900 |
| Editorial after  |                     23.7–68.0 |                      25.4–90.7 |         12 / 900 |

Concurrent builds and tests made these runs noisy. The largest post-change interval
between callbacks was 1,926 ms under contention. These samples include worse outcomes
and establish no overall typing improvement. Recheck on an idle host before drawing
conclusions about the shell.

A **separate** traced production run recorded 20 long gaps across 1,800 workspace keys
and none across 900 minimal keys. During the 404–490 ms gaps Chromium recorded 67–84
BeginFrame events, zero or one DrawFrame and 4.6–17.1 ms inside renderer main-thread
tasks. All keys arrived with the page visible and focused. Eight gaps had no checkpoint
start. Trace output includes event timestamps, timer installation and firing candidates,
simulated write completion, task occupancy and presentation counts. Candidate timers
are matched by duration and proximity. A callback is not proof of a displayed frame,
and uncovered time does not establish a GPU or CPU cause. Profiling adds overhead.
The 450 ms idle timer and maximum recovery deadlines are unchanged.

CPU samples identified per-edit scene parsing as a separate cost. Tracking CR and LF
positions avoids allocating a regex match per line. Ordinary prose skips outline label
parsing. In an isolated, alternating comparison of minified parsers, the median of eight
15-edit batch means for the CRLF fixture fell from 10.6 to 4.6 ms. The original and
revised projections matched across 10,000 generated mixed-ending inputs. The Vitest
benchmark above exercises the same workload without a wall-clock pass threshold.

A follow-up production run without concurrent builds repeated each mode three times.
The p95 input-to-second-callback interval was 10.6 ms in minimal mode, 26.2–27.3 ms
in standard mode and 19.6–20.3 ms in editorial mode. One standard run reached
511.7 ms. The occasional long pause remains reproducible.
