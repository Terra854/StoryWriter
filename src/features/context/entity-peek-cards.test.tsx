/**
 * Tests Entity peek cards behavior for the context feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app context assembly frontend behavior for Entity Peek Cards.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { EntityPeekCard } from './entity-peek-cards';
import { entityPeekFactRows } from './entity-peek-cards.store';
import type { EntityPeekCardData } from './entity-peek-cards.types';

/**
 * Stores the card value used by the Entity peek cards workflow.
 */
const card: EntityPeekCardData = {
  entry_id: 'entry_lyra',
  name: 'Lyra',
  category_id: 'cat_character',
  category_name: 'Character',
  category_icon: 'user',
  category_accent: '#d8a76f',
  status: 'canon',
  summary: 'Bell listener.',
  pinned: false,
  current_state: '1 active fact for year 12',
  facts: [
    {
      id: 'fact_role',
      predicate: 'role',
      value: 'listener',
      source: 'manual',
      status: 'accepted',
      active: true,
      valid_from: 10,
      valid_to: null,
    },
  ],
  notes_excerpt: 'Keeps watch at the inner gate.',
};

/**
 * Covers the behavior where the app renders a compact world entry peek card.
 */
it('renders a compact world entry peek card', () => {
  render(<EntityPeekCard card={card} position={{ x: 24, y: 48 }} />);

  expect(screen.getByRole('dialog', { name: 'Entity peek: Lyra' })).toBeInTheDocument();
  expect(screen.getByText('Character')).toBeInTheDocument();
  expect(screen.getByText('canon')).toBeInTheDocument();
  expect(screen.getByText('Bell listener.')).toBeInTheDocument();
  expect(screen.getByText('listener')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Open entry' })).toBeInTheDocument();
});

/**
 * Covers the behavior where the app builds rows from summary, facts, and notes.
 */
it('builds rows from summary, facts, and notes', () => {
  expect(entityPeekFactRows(card)).toEqual([
    { label: 'Summary', value: 'Bell listener.', active: true },
    { label: 'role', value: 'listener', active: true },
    { label: 'Notes', value: 'Keeps watch at the inner gate.', active: true },
  ]);
});
