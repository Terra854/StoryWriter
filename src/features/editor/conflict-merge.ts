/** Build a conservative three-way preview without writing a file or normalizing manuscript text. */
import type { EditorDraft } from './edit-manuscript-text.api';
import type { OpenDocumentTab } from './multiple-document-tabs.types';

/** A half-open range in the common saved body and the exact replacement from one side. */
interface Replacement {
  from: number;
  to: number;
  text: string;
}

/** A CRLF pair is indivisible. Standalone CR and LF also mark complete lines. */
function lineStart(text: string, offset: number) {
  return (
    offset === 0 ||
    text[offset - 1] === '\n' ||
    (text[offset - 1] === '\r' && text[offset] !== '\n')
  );
}

/** Find one changed line span in linear time. Independent prefix and suffix scans detect
 * ambiguous repeated lines without materializing every line of a large document. */
function replacement(base: string, version: string): Replacement | null {
  if (base === version) return null;
  const limit = Math.min(base.length, version.length);
  let from = 0;
  for (let i = 0; i < limit && base[i] === version[i]; i++) {
    if (lineStart(base, i + 1) && lineStart(version, i + 1)) from = i + 1;
  }
  let suffix = 0;
  for (let n = 1; n <= limit && base[base.length - n] === version[version.length - n]; n++) {
    if (lineStart(base, base.length - n) && lineStart(version, version.length - n)) suffix = n;
  }
  if (from + suffix > limit) return null;
  return { from, to: base.length - suffix, text: version.slice(from, version.length - suffix) };
}

/** Only merge two independent manuscript edits against the tab's exact saved baseline.
 * Changed titles, world metadata and linked offsets need separate author decisions. */
export function previewConflictMerge(tab: OpenDocumentTab, disk: EditorDraft): string | null {
  if (
    tab.kind !== 'manuscript' ||
    !tab.storyId ||
    !tab.documentId ||
    tab.id !== disk.id ||
    !tab.dirty ||
    tab.saving ||
    tab.pendingClose ||
    !tab.diskVersion ||
    !disk.diskVersion ||
    tab.diskVersion === disk.diskVersion ||
    tab.title !== tab.savedTitle ||
    disk.title !== tab.savedTitle ||
    tab.entityLinks?.length ||
    disk.entityLinks?.length
  )
    return null;
  const base = tab.savedContent;
  const local = replacement(base, tab.content);
  const external = replacement(base, disk.content);
  if (!local || !external) return null;
  const [first, last] = local.from < external.from ? [local, external] : [external, local];
  // An insertion touching another change has no unambiguous ordering at that boundary.
  if (
    first.to > last.from ||
    (first.to === last.from && (first.from === first.to || last.from === last.to))
  )
    return null;
  return (
    base.slice(0, first.from) +
    first.text +
    base.slice(first.to, last.from) +
    last.text +
    base.slice(last.to)
  );
}
