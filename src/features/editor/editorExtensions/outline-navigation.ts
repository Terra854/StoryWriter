/**
 * Implements Outline navigation behavior for the editor layer. The file keeps related helpers
 * and declarations together so the workflow has a clear owner.
 */
import { EditorSelection } from '@codemirror/state';
import { EditorView } from '@codemirror/view';

import type { OutlineNavigationItem } from '../outline-navigation.types';

/**
 * Performs the jump To Outline Navigation Item operation used by the Outline navigation
 * workflow.
 */
export function jumpToOutlineNavigationItem(
  view: EditorView | null,
  item: Pick<OutlineNavigationItem, 'position'> | null,
): boolean {
  if (!view || !item || !Number.isFinite(item.position)) return false;
  const position = Math.min(Math.max(0, item.position), view.state.doc.length);
  view.dispatch({
    selection: EditorSelection.cursor(position),
    effects: EditorView.scrollIntoView(position, { y: 'center' }),
  });
  view.focus();
  return true;
}

/**
 * Performs the outline Navigation Attribute operation used by the Outline navigation workflow.
 */
export function outlineNavigationAttribute(
  documentKey: string | null,
): ReturnType<typeof EditorView.editorAttributes.of> {
  return EditorView.editorAttributes.of({
    'data-outline-document': documentKey ?? '',
  });
}
