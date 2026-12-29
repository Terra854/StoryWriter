/**
 * Builds the editor extension for Inline entity links. Isolating CodeMirror behavior here
 * keeps document editing rules reusable across views.
 */
import { manuscriptSource } from '../../shared/components/manuscript-source';
import { editorOffset, sourceOffset } from '../editor/scene-boundaries';
import type { Extension } from '@codemirror/state';
import {
  Decoration,
  EditorView,
  ViewPlugin,
  type DecorationSet,
  type ViewUpdate,
} from '@codemirror/view';

import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import {
  lineLocalMentions,
  resolveEntityMentions,
  scanMentions,
} from './inline-entity-links.store';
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
        if (
          update.docChanged ||
          update.viewportChanged ||
          manuscriptSource(update.startState) !== manuscriptSource(update.state)
        ) {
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
  const { doc } = view.state;
  const raw = manuscriptSource(view.state);
  const from = sourceOffset(raw, doc.lineAt(view.viewport.from).from);
  const to = sourceOffset(raw, doc.lineAt(view.viewport.to).to);
  const active = links.filter((link) => link.document_id === documentId);
  const local = to - from < 16384 && lineLocalMentions(entries, active);
  // Do not truncate a boundary word or alias at the viewport. For explicit links keep
  // the global uniqueness decision, but create CodeMirror marks only for nearby hits.
  const base = local ? from : 0;
  const mentions = local
    ? scanMentions(raw.slice(from, to), entries, [])
    : resolveEntityMentions(raw, entries, active);
  const decorations = [];
  for (const link of mentions) {
    const start = base + link.start;
    const end = base + link.end;
    if (start >= to) break;
    if (!link.entryId || end <= from || end > raw.length) continue;
    const left = editorOffset(raw, start);
    const right = editorOffset(raw, end);
    if (left >= right) continue;
    decorations.push(
      Decoration.mark({
        class: 'cm-entity-link',
        attributes: {
          'data-entry-id': link.entryId,
          'data-link-text': link.text,
          role: 'button',
          tabindex: '0',
          'aria-label': `Preview ${link.text}`,
          title: `Preview ${link.text}`,
        },
      }).range(left, right),
    );
  }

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
