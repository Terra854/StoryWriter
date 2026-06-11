/**
 * Implements Focus mode behavior for the editor layer. The file keeps related helpers and
 * declarations together so the workflow has a clear owner.
 */
import { EditorView } from '@codemirror/view';

/**
 * Performs the focus Mode Editor Attribute operation used by the Focus mode workflow.
 */
export function focusModeEditorAttribute(
  enabled: boolean,
): ReturnType<typeof EditorView.editorAttributes.of> {
  return EditorView.editorAttributes.of({
    'data-focus-mode': enabled ? 'true' : 'false',
  });
}
