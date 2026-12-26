/**
 * Tests Inline suggestion review behavior for the ai feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Inline Suggestion Review.
 */
import { EditorState } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { expect, it, vi } from 'vitest';

import { inlineSuggestionReviewExtension } from './inline-suggestion-review.extension';
import {
  applyInlineSuggestionReview,
  reviewInlineAcceptance,
  stageInlineReview,
  buildInlineSuggestionReviewState,
} from './inline-suggestion-review.store';
import type { SelectionAiSuggestion } from './selection-ai-actions.types';

/**
 * Stores the suggestion value used by the Inline suggestion review workflow.
 */
const suggestion: SelectionAiSuggestion = {
  id: 'selection_rewrite_1',
  workflow: 'rewrite',
  title: 'Rewrite staged',
  explanation: 'Staged rewrite',
  rangeStart: 4,
  rangeEnd: 8,
  originalText: 'rang',
  replacementText: 'tolled',
  hunks: [
    {
      id: 'selection_rewrite_1_hunk_1',
      rangeStart: 4,
      rangeEnd: 8,
      originalText: 'rang',
      replacementText: 'tolled',
      status: 'pending',
    },
  ],
};

/**
 * Covers the behavior where the app creates CodeMirror extensions for inline suggestion review callbacks.
 */
it('creates CodeMirror extensions for inline suggestion review callbacks', () => {
  const extensions = inlineSuggestionReviewExtension(suggestion, {
    onAccept: vi.fn(),
    onReject: vi.fn(),
  });

  expect(extensions.length).toBeGreaterThan(0);
});

/**
 * Covers the behavior where the app resolves and applies review suggestions against current editor content.
 */
it('resolves and applies review suggestions against current editor content', () => {
  const state = buildInlineSuggestionReviewState('The rang bell.', suggestion);

  expect(state.stale).toBe(false);
  expect(state.resolvedSuggestion?.rangeStart).toBe(4);
  expect(applyInlineSuggestionReview('The rang bell.', suggestion)).toBe('The tolled bell.');
});

/**
 * Covers the behavior where the app marks review suggestions stale when the target text no longer exists.
 */
it('marks review suggestions stale when the target text no longer exists', () => {
  const state = buildInlineSuggestionReviewState('The chimed bell.', suggestion);

  expect(state.stale).toBe(true);
  expect(state.resolvedSuggestion).toBeNull();
});

/**
 * Covers the behavior where the app renders staged inserted Markdown as formatted diff preview outside source mode.
 */
it('renders staged inserted Markdown as formatted diff preview outside source mode', () => {
  const view = mountInlineSuggestionPreview({
    sourceMode: false,
    replacementText: 'tolled *softly* with **weight**',
  });

  const inserted = view.dom.querySelector('.cm-ai-diff-insert');
  expect(inserted?.textContent).toBe('tolled softly with weight');
  expect(inserted?.querySelector('.cm-md-italic')?.textContent).toBe('softly');
  expect(inserted?.querySelector('.cm-md-bold')?.textContent).toBe('weight');
  expect(inserted?.textContent).not.toContain('*');

  view.destroy();
});

/**
 * Covers the behavior where the app keeps staged inserted Markdown raw in source mode.
 */
it('keeps staged inserted Markdown raw in source mode', () => {
  const view = mountInlineSuggestionPreview({
    sourceMode: true,
    replacementText: 'tolled *softly* with **weight**',
  });

  const inserted = view.dom.querySelector('.cm-ai-diff-insert');
  expect(inserted?.textContent).toBe('tolled *softly* with **weight**');
  expect(inserted?.querySelector('.cm-md-italic')).toBeNull();
  expect(inserted?.querySelector('.cm-md-bold')).toBeNull();

  view.destroy();
});

/**
 * Renders or coordinates mount Inline Suggestion Preview for the Inline suggestion review UI
 * flow.
 */
function mountInlineSuggestionPreview({
  replacementText,
  sourceMode,
}: {
  replacementText: string;
  sourceMode: boolean;
}): EditorView {
  const parent = document.createElement('div');
  document.body.appendChild(parent);
  const previewSuggestion: SelectionAiSuggestion = {
    ...suggestion,
    replacementText,
    hunks: suggestion.hunks.map((hunk) => ({
      ...hunk,
      replacementText,
    })),
  };

  const view = new EditorView({
    parent,
    state: EditorState.create({
      doc: 'The rang bell.',
      extensions: inlineSuggestionReviewExtension(
        previewSuggestion,
        {
          onAccept: vi.fn(),
          onReject: vi.fn(),
        },
        {
          sourceMode,
        },
      ),
    }),
  });

  const destroy = view.destroy.bind(view);
  view.destroy = () => {
    destroy();
    parent.remove();
  };

  return view;
}

// Identical prose in a different project or document never authorizes acceptance there.
it('binds review to the original tab and requires another click after a unique move', () => {
  const staged = stageInlineReview('The rang bell.', suggestion, 'session:chapter-1')!;
  expect(reviewInlineAcceptance('The rang bell.', staged, 'session:chapter-2').status).toBe(
    'invalid',
  );
  expect(reviewInlineAcceptance('rang and rang', staged, 'session:chapter-1').status).toBe(
    'invalid',
  );
  const moved = reviewInlineAcceptance('🌔 The rang bell.', staged, 'session:chapter-1');
  expect(moved.status).toBe('relocated');
  if (moved.status !== 'relocated') throw new Error('fresh review required');
  expect(moved.suggestion.rangeStart).toBe(7);
  expect(
    reviewInlineAcceptance('🌔 The rang bell.', moved.suggestion, 'session:chapter-1'),
  ).toEqual({
    status: 'accepted',
    content: '🌔 The tolled bell.',
  });
  expect(staged.rangeStart).toBe(4);
});

it('rejects the entire proposal when one hunk is stale, empty, unchanged, rejected or overlapping', () => {
  const first = suggestion.hunks[0];
  const second = {
    ...first,
    id: 'second',
    rangeStart: 9,
    rangeEnd: 13,
    originalText: 'bell',
    replacementText: 'chime',
  };
  const body = 'The rang bell.';
  const valid = { ...suggestion, hunks: [second, first] };
  expect(applyInlineSuggestionReview(body, valid)).toBe('The tolled chime.');
  for (const broken of [
    { ...second, originalText: 'gone' },
    { ...second, replacementText: ' ' },
    { ...second, replacementText: 'bell' },
    { ...second, status: 'rejected' as const },
    { ...first, id: 'other' },
  ]) {
    const invalid = { ...suggestion, hunks: [first, broken] };
    expect(stageInlineReview(body, invalid, 'a')).toBeNull();
    expect(applyInlineSuggestionReview(body, invalid)).toBe(body);
  }
});
