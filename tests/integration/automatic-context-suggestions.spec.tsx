/**
 * Covers the Automatic context suggestions workflow at the React integration layer. These
 * tests document the expected user flow and component collaboration.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { PinContextEntriesView } from '../../src/features/context/pin-context-entries';
import type { PinContextCandidate } from '../../src/features/context/pin-context-entries.types';

/**
 * Stores the entries value used by the Automatic context suggestions workflow.
 */
const entries = [
  {
    id: 'entry_yuzuki',
    project_id: 'project-1',
    category_id: 'cat_character',
    name: 'Yuzuki',
    aliases: [],
    status: 'canon',
    summary: 'Dances in daylight.',
    notes_path: 'world/entries/entry_yuzuki.md',
    pinned: false,
  },
];

/**
 * Stores the automatic Candidates value used by the Automatic context suggestions workflow.
 */
const automaticCandidates: PinContextCandidate[] = [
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
];

/**
 * Covers the behavior where the app lets automatic suggestions be pinned or ignored.
 */
it('lets automatic suggestions be pinned or ignored', () => {
  const onSetEntryPinned = vi.fn();
  const onIgnoreAutomaticEntry = vi.fn();

  render(
    <PinContextEntriesView
      entries={entries}
      automaticCandidates={automaticCandidates}
      onSetEntryPinned={onSetEntryPinned}
      onIgnoreAutomaticEntry={onIgnoreAutomaticEntry}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Pin Yuzuki' }));
  const hide = screen.getByRole('button', { name: 'Hide suggestion for Yuzuki' });
  expect(hide).toHaveAttribute('title', expect.stringContaining('exclude the source'));
  fireEvent.click(hide);

  expect(screen.getByText('Automatically selected')).toBeInTheDocument();
  expect(onSetEntryPinned).toHaveBeenCalledWith('entry_yuzuki', true);
  expect(onIgnoreAutomaticEntry).toHaveBeenCalledWith('entry_yuzuki');
});
