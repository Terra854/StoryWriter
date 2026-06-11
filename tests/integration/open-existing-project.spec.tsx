/**
 * Covers the Open existing project workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { OpenExistingProjectStatus } from '../../src/features/home/open-existing-project';
import { renderApp } from './renderApp';

/**
 * Covers the behavior where the app renders open-existing-project feedback with project identity.
 */
it('renders open-existing-project feedback with project identity', () => {
  renderApp(
    <OpenExistingProjectStatus
      project={{
        project_id: 'existing',
        name: 'Existing Project',
        root_path: '/tmp/existing',
        last_opened_at: new Date().toISOString(),
        last_active_story_id: null,
        last_active_document_id: null,
        last_workspace_mode: 'files',
        missing: false,
        word_count: 0,
        story_count: 1,
        active_branch: 'local',
      }}
    />,
  );

  expect(screen.getByText('Opening Existing Project')).toBeInTheDocument();
});
