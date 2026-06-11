/**
 * Implements Responsive workspace panels behavior for the editor layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import { EditorView } from '@codemirror/view';

import type { ResponsiveWorkspacePanelMode } from '../responsive-workspace-panels.types';

/**
 * Performs the responsive Workspace Panels Editor Attribute operation used by the Responsive
 * workspace panels workflow.
 */
export function responsiveWorkspacePanelsEditorAttribute(
  mode: ResponsiveWorkspacePanelMode,
): ReturnType<typeof EditorView.editorAttributes.of> {
  return EditorView.editorAttributes.of({
    'data-responsive-panel-mode': mode,
  });
}
