/**
 * Tests Context budget awareness behavior for the context feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app context assembly frontend behavior for Context Budget Awareness.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { ContextBudgetAwarenessView } from './context-budget-awareness';
import { buildContextBudgetAwareness } from './context-budget-awareness.store';

/**
 * Covers the behavior where the app shows context size and included count.
 */
it('shows context size and included count', () => {
  const budget = buildContextBudgetAwareness(
    {
      storyId: 'story_1',
      documentId: 'chapter_1',
      title: 'Chapter 1',
      content: 'Short manuscript.',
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

  render(<ContextBudgetAwarenessView budget={budget} />);

  expect(screen.getByLabelText('Context budget')).toBeInTheDocument();
  expect(screen.getByText('1 candidate')).toBeInTheDocument();
  expect(screen.getByText(/Rough source size only/)).toBeInTheDocument();
});

/**
 * Covers the behavior where the app warns without truncating when context exceeds the limit.
 */
it('warns without truncating when context exceeds the limit', () => {
  const budget = buildContextBudgetAwareness(
    {
      storyId: 'story_1',
      documentId: 'chapter_1',
      title: 'Chapter 1',
      content: 'word '.repeat(120),
    },
    [],
    20,
  );

  render(<ContextBudgetAwarenessView budget={budget} />);

  expect(screen.getByText(/source estimate exceeds/)).toBeInTheDocument();
  expect(screen.getByText('0 truncated')).toBeInTheDocument();
});
