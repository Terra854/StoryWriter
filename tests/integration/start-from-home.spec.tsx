/**
 * Covers the Start from home workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { StartFromHomeView } from '../../src/features/home/start-from-home';
import { renderApp } from './renderApp';

/**
 * Covers the behavior where the app keeps the accepted home shell while using supplied project data.
 */
it('keeps the accepted home shell while using supplied project data', () => {
  renderApp(
    <StartFromHomeView
      recentProjects={[
        {
          project_id: 'integrated-project',
          name: 'Integrated Project',
          root_path: '/tmp/storywriter-integrated',
          last_opened_at: new Date().toISOString(),
          last_active_story_id: null,
          last_active_document_id: null,
          last_workspace_mode: 'files',
          missing: false,
          word_count: 42,
          story_count: 1,
          active_branch: 'local',
        },
      ]}
      onOpenProject={() => undefined}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
    />,
  );

  expect(screen.getAllByText('StoryWriter').length).toBeGreaterThan(0);
  expect(screen.getAllByText('Integrated Project').length).toBeGreaterThan(0);
  expect(screen.getByText('Recent projects')).toBeInTheDocument();
  expect(document.querySelectorAll('.traffic .dot')).toHaveLength(0);
});
