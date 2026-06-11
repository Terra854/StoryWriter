/**
 * Tests Rewrite selection behavior for the ai feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Rewrite Selection.
 */
import { expect, it } from 'vitest';

import {
  applyInlineSuggestion,
  buildAskAssistantQuestionFromSelection,
  rangeFromSelection,
  resolveInlineSuggestionForContent,
  selectionHasText,
  suggestionFromResponse,
} from './selection-ai-actions.store';
import type {
  SelectionAiActionResponse,
  SelectionAiSuggestion,
} from './selection-ai-actions.types';

/**
 * Covers the behavior where the app builds selection ranges and assistant questions from selected editor text.
 */
it('builds selection ranges and assistant questions from selected editor text', () => {
  const selection = {
    line: 1,
    column: 10,
    offset: 9,
    selectionStart: 4,
    selectionEnd: 9,
    selectedText: 'bell',
    selectionRect: null,
  };

  expect(selectionHasText(selection)).toBe(true);
  expect(rangeFromSelection(selection)).toEqual({ start: 4, end: 9, text: 'bell' });
  expect(buildAskAssistantQuestionFromSelection('Chapter 1', 'bell')).toContain('Chapter 1');
  expect(buildAskAssistantQuestionFromSelection('Chapter 1', 'bell')).toContain('bell');
  expect(buildAskAssistantQuestionFromSelection('Chapter 1', 'bell', 'Who hears it?')).toContain(
    'Who hears it?',
  );
});

/**
 * Covers the behavior where the app extracts staged replacement text and applies it without changing other content.
 */
it('extracts staged replacement text and applies it without changing other content', () => {
  const response = {
    parsed_response: {
      workflow: 'rewrite',
      status: 'success',
      user_visible_text: 'I slowed the bell beat and staged it for review.',
      proposed_actions: [
        {
          action_type: 'stage_manuscript_text',
          replacement_text: 'tolled once',
        },
      ],
      metadata: {},
      warnings: [],
      errors: [],
    },
    prepared_request: {
      workflow: 'rewrite',
      instruction_template_id: 'rewrite-selection-v1',
      active_document: {
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        excerpt: 'The bell rang.',
        word_count: 3,
        scene_count: 0,
      },
      document_catalog: [],
      context_plan: {
        id: 'context_plan_chapter-1_rewrite',
        workflow: 'rewrite',
        included: [],
        excluded: [],
        truncated: [],
        estimated_input_tokens: 20,
        limit: 32768,
      },
      context_candidates: [],
      messages: [],
    },
    retrieval_steps: [],
    suggestion: {
      id: 'selection_rewrite_9_13',
      workflow: 'rewrite',
      title: 'Rewrite staged',
      explanation: 'I slowed the bell beat and staged it for review.',
      rangeStart: 9,
      rangeEnd: 13,
      originalText: 'rang',
      replacementText: 'tolled once',
      hunks: [],
    },
  } satisfies SelectionAiActionResponse;

  const suggestion = suggestionFromResponse(
    response,
    { start: 9, end: 13, text: 'rang' },
    'rewrite',
  );

  expect(suggestion.hunks).toHaveLength(1);
  expect(suggestion.explanation).toBe('I slowed the bell beat and staged it for review.');
  expect(applyInlineSuggestion('The bell rang.', suggestion)).toBe('The bell tolled once.');
});

/**
 * Covers the behavior where the app re-anchors staged edits when unchanged original text moved once.
 */
it('re-anchors staged edits when unchanged original text moved once', () => {
  const suggestion: SelectionAiSuggestion = {
    id: 'assistant_edit_1',
    workflow: 'assistant_chat',
    title: 'Assistant edit staged',
    explanation: 'Staged rewrite',
    rangeStart: 9,
    rangeEnd: 13,
    originalText: 'rang',
    replacementText: 'tolled once',
    hunks: [
      {
        id: 'assistant_edit_1_hunk_1',
        rangeStart: 9,
        rangeEnd: 13,
        originalText: 'rang',
        replacementText: 'tolled once',
        status: 'pending',
      },
    ],
  };

  const resolved = resolveInlineSuggestionForContent('Quickly, the bell rang.', suggestion);

  expect(resolved?.rangeStart).toBe(18);
  expect(resolved?.rangeEnd).toBe(22);
  expect(applyInlineSuggestion('Quickly, the bell rang.', suggestion)).toBe(
    'Quickly, the bell tolled once.',
  );
});

/**
 * Covers the behavior where the app refuses stale staged edits when the original text was changed or ambiguous.
 */
it('refuses stale staged edits when the original text was changed or ambiguous', () => {
  const suggestion: SelectionAiSuggestion = {
    id: 'assistant_edit_1',
    workflow: 'assistant_chat',
    title: 'Assistant edit staged',
    explanation: 'Staged rewrite',
    rangeStart: 9,
    rangeEnd: 13,
    originalText: 'rang',
    replacementText: 'tolled once',
    hunks: [],
  };

  const ambiguousMovedSuggestion: SelectionAiSuggestion = {
    ...suggestion,
    rangeStart: 0,
    rangeEnd: 4,
  };

  expect(resolveInlineSuggestionForContent('The bell chimed.', suggestion)).toBeNull();
  expect(
    resolveInlineSuggestionForContent(
      'The bell rang, and another bell rang.',
      ambiguousMovedSuggestion,
    ),
  ).toBeNull();
  expect(applyInlineSuggestion('The bell chimed.', suggestion)).toBe('The bell chimed.');
});
