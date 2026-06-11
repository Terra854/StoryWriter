/**
 * Tests Context assembly from worldbuilding behavior for the ai feature. The cases describe
 * the expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Context Assembly From Worldbuilding.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { ContextSelectionTransparencyView } from './context-selection-transparency';
import {
  contextAssemblyCanRun,
  contextPlanSummary,
  contextSelectionRows,
} from './context-assembly-from-worldbuilding.store';
import type { ContextAssemblyPlan } from './context-assembly-from-worldbuilding.types';

/**
 * Stores the plan value used by the Context assembly from worldbuilding workflow.
 */
const plan: ContextAssemblyPlan = {
  id: 'context_plan_chapter-1_assistant_chat',
  workflow: 'assistant_chat',
  included: [
    {
      item_type: 'world_entry',
      id: 'entry_lyra',
      title: 'Lyra',
      content: 'Bell listener.',
      reason: 'Pinned by user',
      priority: 0,
    },
  ],
  truncated: [
    {
      item_type: 'world_entry',
      id: 'entry_home',
      title: 'Home',
      content: 'Shortened.',
      reason: 'Pinned by user; truncated to fit context budget',
      priority: 0,
    },
  ],
  excluded: [
    {
      item_type: 'world_entry',
      id: 'entry_citadel',
      title: 'Citadel',
      content: 'Broken spires.',
      reason: 'Mentioned in active document or question; excluded by context budget',
      priority: 10,
    },
  ],
  estimated_input_tokens: 120,
  limit: 256,
};

/**
 * Covers the behavior where the app summarizes included, truncated, and excluded context selections.
 */
it('summarizes included, truncated, and excluded context selections', () => {
  expect(contextAssemblyCanRun('/tmp/project', 'story-main', 'chapter-1')).toBe(true);
  expect(contextAssemblyCanRun('/tmp/project', null, 'chapter-1')).toBe(false);
  expect(contextPlanSummary(plan)).toBe('1 included · 1 truncated · 1 excluded · 120 / 256 tokens');
  expect(contextSelectionRows(plan).map((row) => [row.state, row.item.title])).toEqual([
    ['included', 'Lyra'],
    ['truncated', 'Home'],
    ['excluded', 'Citadel'],
  ]);
});

/**
 * Covers the behavior where the app renders traceable context selection reasons.
 */
it('renders traceable context selection reasons', () => {
  render(<ContextSelectionTransparencyView plan={plan} />);

  expect(screen.getByRole('region', { name: 'AI context used' })).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: /Context used/ }));
  expect(screen.getByText('Lyra')).toBeInTheDocument();
  expect(screen.getByText('Pinned by user')).toBeInTheDocument();
  expect(screen.getByText('Home')).toBeInTheDocument();
  expect(screen.getByText('Pinned by user; truncated to fit context budget')).toBeInTheDocument();
  expect(screen.getByText('Citadel')).toBeInTheDocument();
  expect(
    screen.getByText('Mentioned in active document or question; excluded by context budget'),
  ).toBeInTheDocument();
});
