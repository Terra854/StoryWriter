/**
 * Builds the editor extension for Inline entity links. Isolating CodeMirror behavior here
 * keeps document editing rules reusable across views.
 */
import { editorText } from '../../shared/components/editor-text';
import type { Extension } from '@codemirror/state';
import {
  Decoration,
  EditorView,
  ViewPlugin,
  type DecorationSet,
  type ViewUpdate,
} from '@codemirror/view';

import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import { buildInlineEntityLinks } from './inline-entity-links.store';
import type { InlineEntityLink, InlineEntityLinkInteraction } from './inline-entity-links.types';

/**
 * Performs the inline Entity Links Extension operation used by the Inline entity links
 * workflow.
 */
export function inlineEntityLinksExtension(
  entries: WorkspaceWorldEntry[],
  documentId: string,
  onOpenEntry?: (entryTarget: string) => void,
  onPeekEntry?: (interaction: InlineEntityLinkInteraction) => void,
  links: InlineEntityLink[] = [],
): Extension[] {
  const decorationPlugin = ViewPlugin.fromClass(
    class {
      decorations: DecorationSet;

      constructor(view: EditorView) {
        this.decorations = buildDecorations(view, entries, documentId, links);
      }

      update(update: ViewUpdate) {
        if (update.docChanged) {
          this.decorations = buildDecorations(update.view, entries, documentId, links);
        }
      }
    },
    {
      decorations: (plugin) => plugin.decorations,
    },
  );

  const handlers = EditorView.domEventHandlers({
    click(event) {
      const target =
        event.target instanceof HTMLElement
          ? event.target.closest<HTMLElement>('.cm-entity-link')
          : null;
      if (!target) return false;
      event.preventDefault();
      openLinkedEntry(target, onOpenEntry, onPeekEntry);
      return true;
    },
    keydown(event) {
      if (event.key !== 'Enter' && event.key !== ' ') return false;
      const target =
        event.target instanceof HTMLElement
          ? event.target.closest<HTMLElement>('.cm-entity-link')
          : null;
      if (!target) return false;
      event.preventDefault();
      openLinkedEntry(target, onOpenEntry, onPeekEntry);
      return true;
    },
  });

  return [decorationPlugin, handlers];
}

/**
 * Performs the build Decorations operation used by the Inline entity links workflow.
 */
function buildDecorations(
  view: EditorView,
  entries: WorkspaceWorldEntry[],
  documentId: string,
  links: InlineEntityLink[],
): DecorationSet {
  if (!entries.length && !links.length) return Decoration.none;
  const decorations = buildInlineEntityLinks(editorText(view.state.doc), entries, documentId, links)
    .filter((link) => link.range_end <= view.state.doc.length)
    .map((link) =>
      Decoration.mark({
        class: 'cm-entity-link',
        attributes: {
          'data-entry-id': link.entry_id,
          'data-link-text': link.text,
          role: 'button',
          tabindex: '0',
          'aria-label': `Preview ${link.text}`,
          title: `Preview ${link.text}`,
        },
      }).range(link.range_start, link.range_end),
    );

  return Decoration.set(decorations, true);
}

/**
 * Performs the open Linked Entry operation used by the Inline entity links workflow.
 */
function openLinkedEntry(
  target: HTMLElement,
  onOpenEntry?: (entryTarget: string) => void,
  onPeekEntry?: (interaction: InlineEntityLinkInteraction) => void,
) {
  const entryId = target.dataset.entryId;
  if (!entryId) return;
  if (onPeekEntry) {
    onPeekEntry({
      entryId,
      text: target.dataset.linkText || target.textContent || '',
      rect: target.getBoundingClientRect(),
    });
    return;
  }
  onOpenEntry?.(`world-entry:${entryId}`);
}
