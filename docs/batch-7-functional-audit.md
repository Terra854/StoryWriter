# Batch 7 functional audit

These checks used synthetic projects on Windows. Live inference, forced exits and timing probes are separate from the automated suite. Results describe these workloads and do not establish general error rates or latency guarantees.

## 7B · Narrative time

The six direct Gemma 4 cases used the local llama.cpp server and an active-document preview. The flashback and the chronological account of an earlier performance both originally generated High findings. Both now reach the author as Info questions with two passages and no correction. Gemma still proposed a conflict in each case. A later violation of the permanent restriction and simultaneous contradictory colors remained High. A change of ownership and a changed belief generated no findings.

The additional check is deliberately narrow. It considers two verified manuscript quotations, a repeated action and a “never again” restriction. It can compare explicit years and asks about uncertain order. It cannot reconstruct a fictional calendar, resolve pronouns or reliably infer narrative time. Scripted tests exercise direct and section routes with earlier and later actions. Preserve the independent wording check before staging any correction.

## 7C · Context boundaries

With a year cutoff and strict filtering, a rewrite preview omitted both a future reference in the same scene and a marker in the next scene. Explicit scene expansion included only the first marker. Nearby expansion included both. The offline provider test checks the actual outgoing prompt. Changing the date, viewpoint or strict mode resets a wider choice. The selected words themselves can still contain spoilers.

## 7A and 7E · Recovery

The full draft remains readable in each private snapshot. When enough of the saved ancestor is identical, the same atomic file stores only the differing ancestor region and reconstruction details. This avoids a chain of dependent files. A one-million-character ASCII draft with a small edit used about 1 MB instead of 2 MB. Six desktop writes took 93–120 ms compared with 113–129 ms in the audit. Both bodies still cross the desktop bridge. Large rewrites can still require a full snapshot.

A forced exit during continuous typing in a 1,039,519-character draft preserved an exact prefix of 375 of 439 added characters. After restart, the application reconstructed the entire saved ancestor and the original manuscript remained unchanged. The final 64 added characters were missing. A short draft retained 423 of 439 added characters. Timing differs between runs. Compact storage does not eliminate the interval before the next checkpoint.

Moving a synthetic project preserved the latest draft and original path. A stale session write from the new folder and a mismatched project ID were rejected. Review distinguishes the two folders. Save All receipts remain bound to the original resolved root and project ID. Identical text does not establish that a different folder is the intended retry destination.

## 7D · Performance

Set `STORYWRITER_TRACE_OPEN=1` to log workspace stage durations without filenames or content. For 300 chapters and 3,000 entries the first workspace read took 6.09 seconds. World metadata accounted for 5.45 seconds and story metadata for 637 ms. The repeat took 64 ms overall. File cache state matters. These timings exclude rendering.

Set `STORYWRITER_EDITOR_KEYS=300` for sustained samples with the production browser benchmark. Three runs with 200,000 words, 500 entries and dense matches measured 900 keys. Two-frame p95 ranged from 28.5 to 34.6 ms. The largest sample was 63.7 ms. Twelve simulated checkpoint starts occurred between measured samples. The earlier 503 ms delay did not recur. These observations cannot attribute that delay to a particular component or measure native disk latency. Keep the existing renderer and bounded readers until traces justify a change.
