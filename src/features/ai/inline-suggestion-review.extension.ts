/**
 * Builds the editor extension for Inline suggestion review. Isolating CodeMirror behavior here
 * keeps document editing rules reusable across views.
 */
import { manuscriptSource } from '../../shared/components/manuscript-source';
import { editorOffset } from '../editor/scene-boundaries';
import { revisionSplice } from '../revisions/revision-history.store';
import type { Extension } from '@codemirror/state';
import {
  Decoration,
  WidgetType,
  ViewPlugin,
  type DecorationSet,
  type EditorView,
  type ViewUpdate,
} from '@codemirror/view';

import { resolveInlineSuggestionReview } from './inline-suggestion-review.store';
import { decisionGroup } from './inline-suggestion-review.decisions';
import type {
  InlineSuggestionReviewCallbacks,
  InlineSuggestionReviewSuggestion,
} from './inline-suggestion-review.types';

/**
 * Performs the inline Suggestion Review Extension operation used by the Inline suggestion
 * review workflow.
 */
export function inlineSuggestionReviewExtension(
  suggestion: InlineSuggestionReviewSuggestion | null,
  callbacks: InlineSuggestionReviewCallbacks,
  options: { sourceMode?: boolean } = {},
): Extension[] {
  const plugin = ViewPlugin.fromClass(
    class {
      decorations: DecorationSet;

      constructor(view: EditorView) {
        this.decorations = buildSuggestionDecorations(view, suggestion, callbacks, options);
      }

      update(update: ViewUpdate) {
        if (
          update.docChanged ||
          (suggestion && manuscriptSource(update.startState) !== manuscriptSource(update.state))
        ) {
          this.decorations = buildSuggestionDecorations(
            update.view,
            suggestion,
            callbacks,
            options,
          );
        }
      }
    },
    {
      decorations: (value) => value.decorations,
    },
  );

  return [plugin];
}

/**
 * Performs the build Suggestion Decorations operation used by the Inline suggestion review
 * workflow.
 */
function buildSuggestionDecorations(
  view: EditorView,
  suggestion: InlineSuggestionReviewSuggestion | null,
  callbacks: InlineSuggestionReviewCallbacks,
  options: { sourceMode?: boolean },
): DecorationSet {
  if (!suggestion) return Decoration.none;

  // AI and historical ranges both refer to the original text, including CRLF.
  const source = manuscriptSource(view.state);
  const resolvedSuggestion = resolveInlineSuggestionReview(source, suggestion);
  if (!resolvedSuggestion) return Decoration.none;

  const decorations = [];
  const length = view.state.doc.length;
  const hunks = resolvedSuggestion.hunks?.length
    ? resolvedSuggestion.hunks
    : [
        {
          id: `${resolvedSuggestion.id}_hunk_1`,
          rangeStart: resolvedSuggestion.rangeStart,
          rangeEnd: resolvedSuggestion.rangeEnd,
          originalText: resolvedSuggestion.originalText,
          replacementText: resolvedSuggestion.replacementText,
          status: 'pending' as const,
        },
      ];

  for (const hunk of hunks) {
    const rangeStart = clamp(editorOffset(source, hunk.rangeStart), 0, length);
    const rangeEnd = clamp(editorOffset(source, hunk.rangeEnd), rangeStart, length);

    if (rangeStart < rangeEnd) {
      decorations.push(
        Decoration.mark({
          class: 'cm-ai-diff-delete',
          attributes: {
            title: 'Original selected text',
          },
        }).range(rangeStart, rangeEnd),
      );
    }

    decorations.push(
      Decoration.widget({
        widget: new InlineSuggestionWidget(
          resolvedSuggestion,
          hunk,
          callbacks,
          !!options.sourceMode,
        ),
        side: 1,
      }).range(rangeEnd),
    );
  }

  return Decoration.set(decorations, true);
}

/**
 * Encapsulates Inline Suggestion Widget behavior for the Inline suggestion review workflow.
 */
class InlineSuggestionWidget extends WidgetType {
  constructor(
    private readonly suggestion: InlineSuggestionReviewSuggestion,
    private readonly hunk: InlineSuggestionReviewSuggestion['hunks'][number],
    private readonly callbacks: InlineSuggestionReviewCallbacks,
    private readonly sourceMode: boolean,
  ) {
    super();
  }

  eq(other: InlineSuggestionWidget): boolean {
    return (
      other.suggestion.id === this.suggestion.id &&
      other.hunk.id === this.hunk.id &&
      other.suggestion.hunks.length === this.suggestion.hunks.length &&
      other.grouped === this.grouped &&
      other.hunk.replacementText === this.hunk.replacementText &&
      other.sourceMode === this.sourceMode
    );
  }

  /** Coupled changes must never look like a one-change decision. */
  private get grouped() {
    return decisionGroup(this.suggestion, this.hunk.id).length > 1;
  }

  toDOM(): HTMLElement {
    const wrapper = document.createElement('span');
    wrapper.className = 'cm-ai-diff-widget';

    const inserted = document.createElement('span');
    inserted.className = 'cm-ai-diff-insert';
    if (this.suggestion[revisionSplice] && !this.hunk.replacementText.trim()) {
      inserted.textContent = this.hunk.replacementText.length
        ? JSON.stringify(this.hunk.replacementText)
        : 'Delete selection';
    } else appendDiffPreviewText(inserted, this.hunk.replacementText, this.sourceMode);
    wrapper.appendChild(inserted);

    const actions = document.createElement('span');
    actions.className = 'cm-ai-diff-actions';
    actions.appendChild(
      this.button(this.grouped ? 'Accept group' : 'Accept', 'accept', () => {
        this.callbacks.onAccept(this.suggestion.id, this.hunk.id);
      }),
    );
    actions.appendChild(
      this.button(this.grouped ? 'Reject group' : 'Reject', 'reject', () => {
        this.callbacks.onReject(this.suggestion.id, this.hunk.id);
      }),
    );
    wrapper.appendChild(actions);

    return wrapper;
  }

  ignoreEvent(): boolean {
    return false;
  }

  private button(label: string, action: string, onClick: () => void): HTMLButtonElement {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = `cm-ai-diff-${action}`;
    button.textContent = label;
    if (this.suggestion.hunks.length > 1 && !this.grouped) {
      const index = this.suggestion.hunks.findIndex((hunk) => hunk.id === this.hunk.id);
      button.setAttribute('aria-label', `${label} change ${index + 1}`);
    }
    // Keep Enter and Space on the native control. Letting them bubble into
    // CodeMirror would edit the manuscript before the button can fire click.
    button.addEventListener('keydown', (event) => event.stopPropagation());
    button.addEventListener('mousedown', (event) => {
      event.preventDefault();
    });
    button.addEventListener('click', (event) => {
      event.preventDefault();
      onClick();
    });
    return button;
  }
}

/**
 * Performs the clamp operation used by the Inline suggestion review workflow.
 */
function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}

/**
 * Performs the append Diff Preview Text operation used by the Inline suggestion review
 * workflow.
 */
function appendDiffPreviewText(parent: HTMLElement, text: string, sourceMode: boolean) {
  if (sourceMode) {
    parent.textContent = text;
    return;
  }

  text.split('\n').forEach((line, index) => {
    if (index > 0) parent.appendChild(document.createTextNode('\n'));
    appendFormattedMarkdownLine(parent, line);
  });
}

/**
 * Performs the append Formatted Markdown Line operation used by the Inline suggestion review
 * workflow.
 */
function appendFormattedMarkdownLine(parent: HTMLElement, line: string) {
  if (/^\s*(-{3,}|\*{3,}|#{3,})\s*$/.test(line)) {
    const leadingWhitespace = line.match(/^\s*/)?.[0] ?? '';
    parent.appendChild(document.createTextNode(leadingWhitespace));
    const sceneBreak = document.createElement('span');
    sceneBreak.className = 'cm-md-scene-break';
    sceneBreak.setAttribute('aria-label', 'Scene break');
    parent.appendChild(sceneBreak);
    return;
  }

  const heading = line.match(/^(\s*)(#{1,6})\s+(.+)$/);
  if (heading) {
    parent.appendChild(document.createTextNode(heading[1]));
    const headingText = document.createElement('span');
    const level = heading[2].length;
    headingText.className = `cm-md-heading-text cm-md-heading-text-${level}`;
    appendFormattedInlineMarkdown(headingText, heading[3]);
    parent.appendChild(headingText);
    return;
  }

  const quote = line.match(/^(\s*)>\s?(.*)$/);
  if (quote) {
    parent.appendChild(document.createTextNode(quote[1]));
    const marker = document.createElement('span');
    marker.className = 'cm-md-quote-marker';
    marker.setAttribute('aria-hidden', 'true');
    marker.textContent = ' ';
    parent.appendChild(marker);
    appendFormattedInlineMarkdown(parent, quote[2]);
    return;
  }

  const unordered = line.match(/^(\s*)[-*+]\s+(.+)$/);
  if (unordered) {
    parent.appendChild(document.createTextNode(unordered[1]));
    const marker = document.createElement('span');
    marker.className = 'cm-md-list-marker';
    marker.setAttribute('aria-hidden', 'true');
    marker.textContent = '•';
    parent.appendChild(marker);
    parent.appendChild(document.createTextNode(' '));
    appendFormattedInlineMarkdown(parent, unordered[2]);
    return;
  }

  const ordered = line.match(/^(\s*)(\d+)[.)]\s+(.+)$/);
  if (ordered) {
    parent.appendChild(document.createTextNode(ordered[1]));
    const marker = document.createElement('span');
    marker.className = 'cm-md-list-marker';
    marker.setAttribute('aria-hidden', 'true');
    marker.textContent = `${ordered[2]}.`;
    parent.appendChild(marker);
    parent.appendChild(document.createTextNode(' '));
    appendFormattedInlineMarkdown(parent, ordered[3]);
    return;
  }

  appendFormattedInlineMarkdown(parent, line);
}

/**
 * Performs the append Formatted Inline Markdown operation used by the Inline suggestion review
 * workflow.
 */
function appendFormattedInlineMarkdown(parent: HTMLElement, text: string) {
  const tokenPattern =
    /\[([^\]\n]+)\]\([^)]+\)|\*\*([^*\n]+)\*\*|__([^_\n]+)__|~~([^~\n]+)~~|`([^`\n]+)`|\*([^*\n]+)\*|_([^_\n]+)_/g;
  let cursor = 0;

  for (const match of text.matchAll(tokenPattern)) {
    const start = match.index ?? 0;
    if (start > cursor) {
      parent.appendChild(document.createTextNode(text.slice(cursor, start)));
    }

    if (match[1]) {
      appendFormattedSpan(parent, 'cm-md-link', match[1]);
    } else if (match[2] || match[3]) {
      appendFormattedSpan(parent, 'cm-md-bold', match[2] || match[3]);
    } else if (match[4]) {
      appendFormattedSpan(parent, 'cm-md-strike', match[4]);
    } else if (match[5]) {
      appendFormattedSpan(parent, 'cm-md-inline-code', match[5]);
    } else if (match[6] || match[7]) {
      appendFormattedSpan(parent, 'cm-md-italic', match[6] || match[7]);
    }

    cursor = start + match[0].length;
  }

  if (cursor < text.length) {
    parent.appendChild(document.createTextNode(text.slice(cursor)));
  }
}

/**
 * Performs the append Formatted Span operation used by the Inline suggestion review workflow.
 */
function appendFormattedSpan(parent: HTMLElement, className: string, text: string) {
  const span = document.createElement('span');
  span.className = className;
  span.textContent = text;
  parent.appendChild(span);
}
