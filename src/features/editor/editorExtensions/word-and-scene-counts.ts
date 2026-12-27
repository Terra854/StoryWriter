/**
 * Implements Word and scene counts behavior for the editor layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import { editorText } from '../../../shared/components/editor-text';
import type { Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';

import { calculateManuscriptMetrics } from '../word-and-scene-counts.store';
import type { ManuscriptMetrics } from '../word-and-scene-counts.types';

/**
 * Performs the manuscript Metrics Extension operation used by the Word and scene counts
 * workflow.
 */
export function manuscriptMetricsExtension(
  onMetrics: (metrics: ManuscriptMetrics) => void,
): Extension {
  return EditorView.updateListener.of((update) => {
    if (!update.docChanged && !update.selectionSet) return;
    onMetrics(
      calculateManuscriptMetrics(editorText(update.state.doc), update.state.selection.main.head),
    );
  });
}
