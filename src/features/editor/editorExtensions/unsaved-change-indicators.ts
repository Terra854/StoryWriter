/**
 * Implements Unsaved change indicators behavior for the editor layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import { EditorView } from '@codemirror/view';
import type { Extension } from '@codemirror/state';

import type { UnsavedChangeStatus } from '../unsaved-change-indicators.types';

/**
 * Performs the unsaved Change Indicator Attributes operation used by the Unsaved change
 * indicators workflow.
 */
export function unsavedChangeIndicatorAttributes(status: UnsavedChangeStatus): Extension {
  return EditorView.editorAttributes.of({
    'data-unsaved-state': status,
  });
}
