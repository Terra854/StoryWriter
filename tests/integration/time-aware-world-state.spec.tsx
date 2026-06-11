/**
 * Covers the Time aware world state workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { TimeAwareWorldStateView } from '../../src/features/world/time-aware-world-state';

/**
 * Covers the behavior where the app renders the active world state for the viewed year.
 */
it('renders the active world state for the viewed year', () => {
  render(
    <TimeAwareWorldStateView
      state={{
        year: 1247,
        entry: {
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
        active_facts: [
          {
            id: 'fact_home',
            predicate: 'home',
            value: 'Citadel',
            valid_from: 1241,
            valid_to: null,
          },
        ],
        inactive_facts: [],
        context_facts: [
          {
            id: 'fact_home',
            predicate: 'home',
            value: 'Citadel',
            valid_from: 1241,
            valid_to: null,
          },
        ],
        workspace: {
          project_id: 'project-1',
          project_name: 'World Project',
          root_path: '/tmp/world-project',
          active_story_id: null,
          active_document_id: null,
          stories: [],
          documents: [],
          world_categories: [],
          world_entries: [],
        },
      }}
    />,
  );

  expect(screen.getByText('Lyra')).toBeInTheDocument();
  expect(screen.getByText('Inferred for 1247')).toBeInTheDocument();
  expect(screen.getByText('home: Citadel')).toBeInTheDocument();
});
