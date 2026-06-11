/**
 * Covers the Remove recent project workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StartFromHomeView } from '../../src/features/home/start-from-home';
import { renderApp } from './renderApp';

/**
 * Covers the behavior where the app removes missing recent projects without opening them.
 */
it('removes missing recent projects without opening them', () => {
  const onOpenProject = vi.fn();
  const onOpenRecentProject = vi.fn();
  const onRemoveRecentProject = vi.fn();

  renderApp(
    <StartFromHomeView
      recentProjects={[
        {
          project_id: 'missing-project',
          name: 'Missing Home Project',
          root_path: '/tmp/missing-home-project',
          last_opened_at: '2026-05-01T12:00:00Z',
          last_active_story_id: 'story-main',
          last_active_document_id: 'chapter-1',
          last_workspace_mode: 'files',
          missing: true,
          word_count: 0,
          story_count: 1,
          active_branch: 'local',
        },
      ]}
      onOpenProject={onOpenProject}
      onOpenRecentProject={onOpenRecentProject}
      onRemoveRecentProject={onRemoveRecentProject}
      onNewStory={() => undefined}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: /locate/i }));
  expect(onOpenProject).toHaveBeenCalledTimes(1);

  fireEvent.click(screen.getByTitle('Remove Missing Home Project from Recent Projects'));
  expect(onRemoveRecentProject).toHaveBeenCalledWith('/tmp/missing-home-project');
  expect(onOpenRecentProject).not.toHaveBeenCalled();
});
