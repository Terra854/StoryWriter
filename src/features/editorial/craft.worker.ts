/** One isolated index per review. Never persist, log or send the manuscript to a model. */
import { CraftIndex, type ChapterText } from './craft-index';

/** Only one chapter is in flight. The UI requests a report once paused or complete. */
export type Work = { chapter: Omit<ChapterText, 'version'>; topic: string } | { report: true };

let index: CraftIndex | undefined;

/** Use the same UTF-8 SHA-256 digest as the native story_memory source_version. */
async function processChapter(message: Work) {
  if ('report' in message) return index?.report() ?? { findings: [], limits: [] };
  index ??= new CraftIndex(message.topic);
  const bytes = new globalThis.TextEncoder().encode(message.chapter.text);
  const hash = await globalThis.crypto.subtle.digest('SHA-256', bytes);
  const version = Array.from(new Uint8Array(hash), (n) => n.toString(16).padStart(2, '0')).join('');
  return index.add({ ...message.chapter, version });
}

globalThis.onmessage = ({ data }: { data: Work }) => {
  void processChapter(data).then(
    (reply) => globalThis.postMessage(reply),
    // A partially built index cannot safely be used after a worker failure.
    () => globalThis.postMessage({ failed: true }),
  );
};
