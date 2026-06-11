/**
 * Implements Activity bar modes behavior for the editor layer. The file keeps related helpers
 * and declarations together so the workflow has a clear owner.
 */
import type { Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';

/**
 * Performs the activity Mode Attribute operation used by the Activity bar modes workflow.
 */
export function activityModeAttribute(mode: string): Extension {
  return EditorView.editorAttributes.of({ 'data-activity-mode': mode });
}
