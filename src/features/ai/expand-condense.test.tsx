/**
 * Tests Expand condense behavior for the ai feature. The cases describe the expected contract
 * for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Expand Condense.
 */
import { expect, it } from 'vitest';

import { defaultSelectionInstruction, suggestionFromResponse } from './selection-ai-actions.store';
import type { SelectionAiActionResponse } from './selection-ai-actions.types';

/**
 * Renders or coordinates response For for the Expand condense UI flow.
 */
function responseFor(
  workflow: 'expand' | 'condense',
  replacementText: string,
): SelectionAiActionResponse {
  const summary =
    workflow === 'expand'
      ? 'I expanded the selected beat and staged the added detail for review.'
      : 'I condensed the selected beat and staged the tighter version for review.';
  return {
    parsed_response: {
      workflow,
      status: 'success',
      user_visible_text: summary,
      proposed_actions: [
        {
          action_type: 'stage_manuscript_text',
          replacement_text: replacementText,
        },
      ],
      metadata: {},
      warnings: [],
      errors: [],
    },
    prepared_request: {
      workflow,
      instruction_template_id: `${workflow}-selection-v1`,
      active_document: {
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        excerpt: 'She waited.',
        word_count: 2,
        scene_count: 0,
      },
      document_catalog: [],
      context_plan: {
        id: `context_plan_chapter-1_${workflow}`,
        workflow,
        included: [],
        excluded: [],
        truncated: [],
        estimated_input_tokens: 10,
        limit: 32768,
      },
      context_candidates: [],
      messages: [],
    },
    retrieval_steps: [],
    suggestion: {
      id: `selection_${workflow}`,
      workflow,
      title: `${workflow} staged`,
      explanation: summary,
      rangeStart: 0,
      rangeEnd: 11,
      originalText: 'She waited.',
      replacementText,
      hunks: [],
    },
  };
}

/**
 * Covers the behavior where the app normalizes expansion and condensation staged responses.
 */
it('normalizes expansion and condensation staged responses', () => {
  expect(defaultSelectionInstruction('expand')).toContain('Expand');
  expect(defaultSelectionInstruction('expand')).toContain('longer');
  expect(defaultSelectionInstruction('condense')).toContain('Condense');
  expect(defaultSelectionInstruction('condense')).toContain('shorter');
  expect(defaultSelectionInstruction('condense')).toContain('Do not add');

  expect(
    suggestionFromResponse(
      responseFor('expand', 'She waited by the gate.'),
      { start: 0, end: 11, text: 'She waited.' },
      'expand',
    ).replacementText,
  ).toBe('She waited by the gate.');

  const condensed = suggestionFromResponse(
    responseFor('condense', 'She waited.'),
    { start: 0, end: 11, text: 'She waited.' },
    'condense',
  );
  expect(condensed.replacementText).toBe('She waited.');
  expect(condensed.explanation).toBe(
    'I condensed the selected beat and staged the tighter version for review.',
  );
});
