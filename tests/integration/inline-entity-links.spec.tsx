/**
 * Covers the Inline entity links workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { InlineEntityLinksView } from '../../src/features/context/inline-entity-links';
import { buildInlineEntityLinks } from '../../src/features/context/inline-entity-links.store';

/**
 * Covers the behavior where the app shows detected inline entity links for manuscript mentions.
 */
it('shows detected inline entity links for manuscript mentions', () => {
  const links = buildInlineEntityLinks(
    'Lyra reached the Citadel.',
    [
      {
        id: 'entry_lyra',
        project_id: 'project-1',
        category_id: 'cat_character',
        name: 'Lyra',
        aliases: [],
        status: 'draft',
        summary: '',
        notes_path: 'world/entries/entry_lyra.md',
        pinned: false,
      },
      {
        id: 'entry_citadel',
        project_id: 'project-1',
        category_id: 'cat_location',
        name: 'Citadel',
        aliases: [],
        status: 'draft',
        summary: '',
        notes_path: 'world/entries/entry_citadel.md',
        pinned: false,
      },
    ],
    'chapter-1',
  );

  render(<InlineEntityLinksView links={links} />);

  expect(screen.getByText('Lyra -> entry_lyra')).toBeInTheDocument();
  expect(screen.getByText('Citadel -> entry_citadel')).toBeInTheDocument();
});
