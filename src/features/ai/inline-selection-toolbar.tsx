/**
 * Renders the Inline selection toolbar interface for the ai feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { ManuscriptCursorPosition } from '../../shared/components/ManuscriptEditor';

/**
 * Describes the Inline Selection Toolbar Props shape used by the Inline selection toolbar
 * workflow.
 */
interface InlineSelectionToolbarProps {
  selection: ManuscriptCursorPosition | null;
  processingAction?: string | null;
  onAsk: () => void;
  onRewrite: () => void;
  onExpand: () => void;
  onCondense: () => void;
  onCustomize?: () => void;
}

/**
 * Renders or coordinates Inline Selection Toolbar for the Inline selection toolbar UI flow.
 */
export function InlineSelectionToolbar({
  selection,
  processingAction,
  onAsk,
  onRewrite,
  onExpand,
  onCondense,
  onCustomize,
}: InlineSelectionToolbarProps) {
  if (!selection?.selectionRect || selection.selectedText.trim().length === 0) return null;

  const rect = selection.selectionRect;
  const viewportWidth = typeof window === 'undefined' ? 1024 : window.innerWidth;
  // Reserve space for the full row, including the custom action at the right edge.
  const inset = Math.min(viewportWidth / 2, 210);
  const left = Math.min(Math.max(rect.left + rect.width / 2, inset), viewportWidth - inset);
  const top = Math.max(8, rect.top - 48);
  const disabled = !!processingAction;

  return (
    <div
      className="inline-selection-toolbar"
      style={{ left, top, maxWidth: 'calc(100vw - 24px)', overflowX: 'auto' }}
      onMouseDown={(event) => event.preventDefault()}
      role="toolbar"
      aria-label="Selected text AI actions"
    >
      <button type="button" onClick={onAsk} disabled={disabled}>
        Ask
      </button>
      <span aria-hidden="true" />
      <button type="button" onClick={onRewrite} disabled={disabled}>
        {processingAction === 'rewrite' ? 'Rewriting...' : 'Rewrite'}
      </button>
      <button type="button" onClick={onExpand} disabled={disabled}>
        {processingAction === 'expand' ? 'Expanding...' : 'Expand'}
      </button>
      <button type="button" onClick={onCondense} disabled={disabled}>
        {processingAction === 'condense' ? 'Condensing...' : 'Condense'}
      </button>
      {onCustomize && (
        <button type="button" disabled={disabled} onClick={onCustomize}>
          Custom…
        </button>
      )}
    </div>
  );
}
