/**
 * Implements Close project safely behavior for the editor layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import type { Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';

/**
 * Performs the close Protection Attribute operation used by the Close project safely workflow.
 */
export function closeProtectionAttribute(protectedDocument: boolean): Extension {
  return EditorView.editorAttributes.of({
    'data-close-protected': protectedDocument ? 'true' : 'false',
  });
}
