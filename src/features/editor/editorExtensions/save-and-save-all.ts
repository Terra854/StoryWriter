/**
 * Implements Save and save all behavior for the editor layer. The file keeps related helpers
 * and declarations together so the workflow has a clear owner.
 */
import type { Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';

/**
 * Performs the save Status Attribute operation used by the Save and save all workflow.
 */
export function saveStatusAttribute(status: 'clean' | 'dirty' | 'saving'): Extension {
  return EditorView.editorAttributes.of({ 'data-save-status': status });
}
