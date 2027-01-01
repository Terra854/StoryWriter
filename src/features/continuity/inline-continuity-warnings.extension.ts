/**
 * Builds the editor extension for Inline continuity warnings. Isolating CodeMirror behavior
 * here keeps document editing rules reusable across views.
 */
import type { Extension } from '@codemirror/state';
import {
  Decoration,
  EditorView,
  ViewPlugin,
  type DecorationSet,
  type ViewUpdate,
} from '@codemirror/view';

import { inlineContinuityWarningClass } from './inline-continuity-warnings.store';
import type { InlineContinuityWarning } from './inline-continuity-warnings.types';

/**
 * Performs the inline Continuity Warnings Extension operation used by the Inline continuity
 * warnings workflow.
 */
export function inlineContinuityWarningsExtension(
  warnings: InlineContinuityWarning[],
  selectedIssueId: string | null | undefined,
  onSelectIssue?: (issueId: string, start?: number) => void,
): Extension[] {
  const plugin = ViewPlugin.fromClass(
    class {
      decorations: DecorationSet;

      constructor(view: EditorView) {
        this.decorations = buildWarningDecorations(view, warnings, selectedIssueId);
      }

      update(update: ViewUpdate) {
        if (update.docChanged) {
          this.decorations = buildWarningDecorations(update.view, warnings, selectedIssueId);
        }
      }
    },
    {
      decorations: (value) => value.decorations,
    },
  );

  const handlers = EditorView.domEventHandlers({
    click(event) {
      const target =
        event.target instanceof HTMLElement
          ? event.target.closest<HTMLElement>('.cm-continuity-warning')
          : null;
      if (!target?.dataset.continuityIssueId) return false;
      event.preventDefault();
      onSelectIssue?.(target.dataset.continuityIssueId, Number(target.dataset.passageStart));
      return true;
    },
    keydown(event) {
      if (event.key !== 'Enter' && event.key !== ' ') return false;
      const target =
        event.target instanceof HTMLElement
          ? event.target.closest<HTMLElement>('.cm-continuity-warning')
          : null;
      if (!target?.dataset.continuityIssueId) return false;
      event.preventDefault();
      onSelectIssue?.(target.dataset.continuityIssueId, Number(target.dataset.passageStart));
      return true;
    },
  });

  return [plugin, handlers];
}

/**
 * Performs the build Warning Decorations operation used by the Inline continuity warnings
 * workflow.
 */
function buildWarningDecorations(
  view: EditorView,
  warnings: InlineContinuityWarning[],
  selectedIssueId: string | null | undefined,
): DecorationSet {
  const length = view.state.doc.length;
  const decorations = warnings
    .filter((warning) => warning.range.start < warning.range.end && warning.range.end <= length)
    .map((warning) =>
      Decoration.mark({
        class: [
          'cm-continuity-warning',
          inlineContinuityWarningClass(warning),
          warning.issueId === selectedIssueId ? 'selected' : '',
        ]
          .filter(Boolean)
          .join(' '),
        attributes: {
          'data-continuity-issue-id': warning.issueId,
          'data-passage-start': String(warning.sourceStart ?? warning.range.start),
          role: 'button',
          tabindex: '0',
          title: `Model interpretation — ${warning.message}`,
          'aria-label': `Continuity check — model interpretation — ${warning.message}`,
        },
      }).range(warning.range.start, warning.range.end),
    );

  return Decoration.set(decorations, true);
}
