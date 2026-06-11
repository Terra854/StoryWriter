/**
 * Implements Multiple document tabs behavior for the editor layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import type { Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';

/**
 * Performs the active Document Tab Attribute operation used by the Multiple document tabs
 * workflow.
 */
export function activeDocumentTabAttribute(tabId: string | null): Extension {
  return EditorView.editorAttributes.of({
    'data-active-document-tab': tabId ?? '',
  });
}
