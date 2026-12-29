/** Capture raw editor coordinates separately from the CodeMirror highlight and model question. */
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import { editorOffset } from '../editor/scene-boundaries';
import type { AskSelectionAttachment } from './assistant-chat.types';
import type { SelectionTextRange } from './selection-ai-actions.types';

/** A fresh tab or explicit reload invalidates an otherwise identical passage. */
export interface AskSelectionSnapshot extends AskSelectionAttachment {
  lifetime?: number;
  reloadEpoch?: number;
  invalidated?: boolean;
}

/** Refuse boundaries inside a surrogate pair or between the bytes of a CRLF line break. */
function boundary(source: string, offset: number) {
  return (
    Number.isSafeInteger(offset) &&
    offset >= 0 &&
    offset <= source.length &&
    !(source[offset - 1] === '\r' && source[offset] === '\n') &&
    !(
      /[\uD800-\uDBFF]/.test(source[offset - 1] ?? '') &&
      /[\uDC00-\uDFFF]/.test(source[offset] ?? '')
    )
  );
}

/** Never trim the submitted prose or relocate a changed selection to an identical phrase. */
export function captureAskSelection(
  projectId: string,
  tab: OpenDocumentTab | null,
  range: SelectionTextRange | null,
): AskSelectionSnapshot | null {
  const storyId = tab?.kind === 'worldEntry' ? 'world-entry' : tab?.storyId;
  const documentId = tab?.kind === 'worldEntry' ? tab.entryId : tab?.documentId;
  if (
    !projectId ||
    !tab ||
    !storyId ||
    !documentId ||
    !range?.text.trim() ||
    !boundary(tab.content, range.start) ||
    !boundary(tab.content, range.end) ||
    range.end <= range.start ||
    tab.content.slice(range.start, range.end) !== range.text
  )
    return null;
  return {
    ...range,
    projectId,
    storyId,
    documentId,
    generation: tab.generation,
    lifetime: tab.undoLifetime,
    reloadEpoch: tab.reloadEpoch,
    scope: 'selection',
  };
}

/** A tombstone keeps an invalid attachment from silently becoming a full-chapter question. */
export function askSelectionCurrent(
  snapshot: AskSelectionSnapshot,
  projectId: string,
  tab: OpenDocumentTab | null,
) {
  if (
    snapshot.invalidated ||
    snapshot.projectId !== projectId ||
    !tab ||
    snapshot.generation !== tab.generation ||
    snapshot.lifetime !== tab.undoLifetime ||
    snapshot.reloadEpoch !== tab.reloadEpoch
  )
    return false;
  const current = captureAskSelection(projectId, tab, snapshot);
  return current?.storyId === snapshot.storyId && current.documentId === snapshot.documentId;
}

/** Only the highlight uses LF-normalized offsets. The wire range always targets original bytes. */
export function askSelectionHighlight(snapshot: AskSelectionSnapshot, source: string) {
  return {
    ...snapshot,
    start: editorOffset(source, snapshot.start),
    end: editorOffset(source, snapshot.end),
  };
}
