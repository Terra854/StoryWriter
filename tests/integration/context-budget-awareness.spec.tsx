/**
 * Covers the Context budget awareness workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { AssistantChatView } from '../../src/features/ai/assistant-chat';
import { buildContextBudgetAwareness } from '../../src/features/context/context-budget-awareness.store';

/**
 * Covers the behavior where the app shows pre-request context budget in the assistant panel.
 */
it('shows pre-request context budget in the assistant panel', () => {
  const budget = buildContextBudgetAwareness(
    {
      storyId: 'story_1',
      documentId: 'chapter_1',
      title: 'Chapter 1',
      content: 'The active manuscript mentions Yuzuki.',
    },
    [
      {
        item_type: 'world_entry',
        id: 'entry_yuzuki',
        title: 'Yuzuki',
        content: 'Dances in daylight.',
        reason: 'Mentioned in active document',
        priority: 10,
        source: 'automatic',
        inclusion: 'selected',
      },
    ],
    4096,
  );

  render(
    <AssistantChatView
      activeDocument={{
        story_id: 'story_1',
        document_id: 'chapter_1',
        title: 'Chapter 1',
        content: 'The active manuscript mentions Yuzuki.',
        word_count: 5,
        scene_count: 1,
      }}
      contextCandidates={[]}
      contextBudget={budget}
      messages={[]}
      onAsk={vi.fn()}
    />,
  );

  expect(screen.getByLabelText('Context budget')).toBeInTheDocument();
  expect(screen.getByText('1 candidate')).toBeInTheDocument();
  expect(screen.getByText(/Rough source size only/)).toBeInTheDocument();
  expect(screen.queryByText(/Context fits within/)).not.toBeInTheDocument();
});
