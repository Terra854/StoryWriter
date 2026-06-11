/**
 * Tests Pin context entries behavior for the context feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app context assembly frontend behavior for Pin Context Entries.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { PinContextEntriesView } from './pin-context-entries';
import {
  buildPinnedContextCandidates,
  mergePinnedAndAutomaticContextCandidates,
} from './pin-context-entries.store';
import type { PinContextCandidate } from './pin-context-entries.types';

/**
 * Stores the entries value used by the Pin context entries workflow.
 */
const entries = [
  {
    id: 'entry_lyra',
    project_id: 'project-1',
    category_id: 'cat_character',
    name: 'Lyra',
    aliases: [],
    status: 'draft',
    summary: 'Bell listener.',
    notes_path: 'world/entries/entry_lyra.md',
    pinned: true,
  },
  {
    id: 'entry_citadel',
    project_id: 'project-1',
    category_id: 'cat_location',
    name: 'Citadel',
    aliases: [],
    status: 'canon',
    summary: 'Broken spires.',
    notes_path: 'world/entries/entry_citadel.md',
    pinned: false,
  },
];

/**
 * Covers the behavior where the app projects pinned world entries as guaranteed context candidates.
 */
it('projects pinned world entries as guaranteed context candidates', () => {
  const candidates = buildPinnedContextCandidates(entries);

  expect(candidates).toEqual([
    expect.objectContaining({
      id: 'entry_lyra',
      title: 'Lyra',
      source: 'pinned',
      inclusion: 'guaranteed',
      reason: 'Pinned by user',
    }),
  ]);
});

/**
 * Covers the behavior where the app keeps automatic context candidates alongside guaranteed pinned entries.
 */
it('keeps automatic context candidates alongside guaranteed pinned entries', () => {
  const automatic: PinContextCandidate[] = [
    {
      item_type: 'world_entry',
      id: 'entry_citadel',
      title: 'Citadel',
      content: 'Broken spires.',
      reason: 'Mentioned in active manuscript',
      priority: 10,
      source: 'automatic',
      inclusion: 'selected',
    },
  ];

  const merged = mergePinnedAndAutomaticContextCandidates(entries, automatic);

  expect(merged.map((candidate) => [candidate.id, candidate.source, candidate.inclusion])).toEqual([
    ['entry_lyra', 'pinned', 'guaranteed'],
    ['entry_citadel', 'automatic', 'selected'],
  ]);
});

/**
 * Covers the behavior where the app renders pinned candidates with an unpin action.
 */
it('renders pinned candidates with an unpin action', () => {
  const onSetEntryPinned = vi.fn();

  render(
    <PinContextEntriesView
      entries={entries}
      automaticCandidates={[]}
      onSetEntryPinned={onSetEntryPinned}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Unpin Lyra' }));

  expect(screen.getByText('Guaranteed context candidates')).toBeInTheDocument();
  expect(screen.getByText('Lyra')).toBeInTheDocument();
  expect(onSetEntryPinned).toHaveBeenCalledWith('entry_lyra', false);
});
