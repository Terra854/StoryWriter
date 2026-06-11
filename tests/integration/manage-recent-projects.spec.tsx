/**
 * Covers the Manage recent projects workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StartFromHomeView } from '../../src/features/home/start-from-home';
import { renderApp } from './renderApp';

/**
 * Covers the behavior where the app opens and removes recent projects from the home management list.
 */
it('opens and removes recent projects from the home management list', () => {
  const onOpenRecentProject = vi.fn();
  const onRemoveRecentProject = vi.fn();

  renderApp(
    <StartFromHomeView
      recentProjects={[
        {
          project_id: 'recent-project',
          name: 'Managed Home Project',
          root_path: '/tmp/managed-home-project',
          last_opened_at: new Date().toISOString(),
          last_active_story_id: 'story-main',
          last_active_document_id: 'chapter-1',
          last_workspace_mode: 'files',
          missing: false,
          word_count: 800,
          story_count: 1,
          active_branch: 'local',
        },
      ]}
      onOpenProject={() => undefined}
      onOpenRecentProject={onOpenRecentProject}
      onRemoveRecentProject={onRemoveRecentProject}
      onNewStory={() => undefined}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: /^open$/i }));
  expect(onOpenRecentProject).toHaveBeenCalledWith('/tmp/managed-home-project');

  fireEvent.click(screen.getByTitle('Remove Managed Home Project from Recent Projects'));
  expect(onRemoveRecentProject).toHaveBeenCalledWith('/tmp/managed-home-project');
});
