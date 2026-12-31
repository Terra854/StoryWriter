/** Construct a transient source location only for the active manuscript draft. */
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { ReviewTarget } from './library';

/** A draft snapshot must belong to the same verified chapter as the visible range. */
export function reviewTarget(
  tab: OpenDocumentTab | null,
  range: { start: number; end: number; text: string } | null,
): ReviewTarget | null {
  if (
    !tab ||
    tab.kind !== 'manuscript' ||
    !tab.storyId ||
    !tab.documentId ||
    !tab.diskVersion ||
    !range?.text.trim() ||
    range.start < 0 ||
    range.end <= range.start ||
    range.end > tab.content.length ||
    tab.content.slice(range.start, range.end) !== range.text
  )
    return null;
  return {
    story_id: tab.storyId,
    document_id: tab.documentId,
    disk_version: tab.diskVersion,
    start: range.start,
    end: range.end,
    quote: range.text,
    content: tab.dirty ? tab.content : null,
  };
}
