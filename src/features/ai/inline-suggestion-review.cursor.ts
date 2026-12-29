/** Cursor authority is local to the proposal and cannot be supplied by model JSON. */
import type { SelectionAiSuggestion } from './selection-ai-actions.types';
import type { EditorView } from '@codemirror/view';
import { manuscriptSource } from '../../shared/components/manuscript-source';
import { sourceOffset } from '../editor/scene-boundaries';

/** Read the actual editor, never an old cursor captured before an asynchronous response. */
export function insertionCursor(view: EditorView | null, source: string) {
  if (!view || manuscriptSource(view.state) !== source) return null;
  const selection = view.state.selection;
  return selection.ranges.length === 1 && selection.main.empty
    ? sourceOffset(source, selection.main.head)
    : null;
}

/** The immutable raw draft is an exact version check. Reuse its string reference
 * for the lifetime of the local suggestion instead of accepting a matching prefix. */
const insertion = Symbol('approved cursor');
type BoundInsertion = SelectionAiSuggestion & {
  [insertion]?: {
    target: string;
    draft: string;
    generation?: number;
    at: number;
    left: string;
    right: string;
  };
};

/** Never split a Unicode character or half of a Windows line ending. */
export function dividesSourceUnit(content: string, at: number) {
  const a = content.charAt(at - 1);
  const b = content.charAt(at);
  return (a === '\r' && b === '\n') || (/[\uD800-\uDBFF]/.test(a) && /[\uDC00-\uDFFF]/.test(b));
}

/** Only the local caller holding the original approval can bind a continuation.
 * A proposal reopened from chat keeps the symbol through object spread, never through JSON. */
export function bindCursorInsertion(
  suggestion: SelectionAiSuggestion,
  source: string,
  offset: number,
  targetId: string,
  generation?: number,
): BoundInsertion | null {
  if (
    !targetId ||
    !suggestion ||
    (suggestion.targetId && suggestion.targetId !== targetId) ||
    !Number.isSafeInteger(offset) ||
    offset < 0 ||
    offset > source.length ||
    dividesSourceUnit(source, offset)
  )
    return null;
  const bound: BoundInsertion = {
    ...suggestion,
    targetId,
    [insertion]: {
      target: targetId,
      draft: source,
      generation,
      at: offset,
      left: source.slice(Math.max(0, offset - 48), offset),
      right: source.slice(offset, offset + 48),
    },
  };
  return validInsertion(source, bound, offset, generation) ? bound : null;
}

/** No relocation is safe for an empty range. Current cursor is required at each
 * author decision, while passive CodeMirror rendering only resolves its fixed anchor. */
export function validInsertion(
  content: string,
  suggestion: BoundInsertion,
  cursor?: number | null,
  generation?: number,
) {
  const binding = suggestion[insertion];
  const hunk = suggestion.hunks?.[0];
  return (
    !!binding &&
    suggestion.workflow === 'continue' &&
    binding.target === suggestion.targetId &&
    binding.draft === content &&
    (cursor === undefined || (cursor === binding.at && generation === binding.generation)) &&
    suggestion.rangeStart === binding.at &&
    suggestion.rangeEnd === binding.at &&
    suggestion.originalText === '' &&
    !!hunk &&
    suggestion.hunks.length === 1 &&
    hunk.rangeStart === binding.at &&
    hunk.rangeEnd === binding.at &&
    hunk.originalText === '' &&
    hunk.status === 'pending' &&
    !!hunk.id &&
    hunk.replacementText === suggestion.replacementText &&
    !!hunk.replacementText.trim() &&
    content.slice(Math.max(0, binding.at - 48), binding.at) === binding.left &&
    content.slice(binding.at, binding.at + 48) === binding.right
  );
}
