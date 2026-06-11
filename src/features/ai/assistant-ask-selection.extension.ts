/**
 * Builds the editor extension for Assistant ask selection. Isolating CodeMirror behavior here
 * keeps document editing rules reusable across views.
 */
import type { Extension } from '@codemirror/state';
import { Decoration, ViewPlugin, type DecorationSet, type EditorView } from '@codemirror/view';

import type { SelectionTextRange } from './selection-ai-actions.types';

/**
 * Performs the assistant Ask Selection Extension operation used by the Assistant ask selection
 * workflow.
 */
export function assistantAskSelectionExtension(selection: SelectionTextRange | null): Extension[] {
  const plugin = ViewPlugin.fromClass(
    class {
      decorations: DecorationSet;

      constructor(view: EditorView) {
        this.decorations = buildAskSelectionDecorations(view, selection);
      }

      update() {
        return;
      }
    },
    {
      decorations: (value) => value.decorations,
    },
  );

  return [plugin];
}

/**
 * Performs the build Ask Selection Decorations operation used by the Assistant ask selection
 * workflow.
 */
function buildAskSelectionDecorations(
  view: EditorView,
  selection: SelectionTextRange | null,
): DecorationSet {
  if (!selection) return Decoration.none;

  const length = view.state.doc.length;
  const rangeStart = clamp(selection.start, 0, length);
  const rangeEnd = clamp(selection.end, rangeStart, length);
  if (rangeStart === rangeEnd) return Decoration.none;

  return Decoration.set([
    Decoration.mark({
      class: 'cm-ai-ask-highlight',
      attributes: {
        title: 'Selected passage attached to Assistant Ask mode',
      },
    }).range(rangeStart, rangeEnd),
  ]);
}

/**
 * Performs the clamp operation used by the Assistant ask selection workflow.
 */
function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}
