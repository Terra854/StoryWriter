/**
 * Implements Project tree navigation behavior for the editor layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import type { Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';

/**
 * Performs the project Tree Target Attribute operation used by the Project tree navigation
 * workflow.
 */
export function projectTreeTargetAttribute(targetId: string | null): Extension {
  return EditorView.editorAttributes.of({
    'data-project-tree-target': targetId ?? '',
  });
}
