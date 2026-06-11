/**
 * Tests Manage recent projects behavior for the home feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app home and project entry frontend behavior for Manage Recent Projects.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StartFromHomeView } from './start-from-home';
import {
  removeRecentProjectFromList,
  summarizeRecentProjects,
} from './manage-recent-projects.store';
import type { StartFromHomeRecentProject } from './start-from-home.types';

/**
 * Stores the recent Projects value used by the Manage recent projects workflow.
 */
const recentProjects: StartFromHomeRecentProject[] = [
  {
    project_id: 'project-latest',
    name: 'Latest Draft',
    root_path: '/tmp/latest-draft',
    last_opened_at: new Date().toISOString(),
    last_active_story_id: 'story-main',
    last_active_document_id: 'chapter-1',
    last_workspace_mode: 'files',
    missing: false,
    word_count: 2400,
    story_count: 2,
    active_branch: 'local',
  },
  {
    project_id: 'project-missing',
    name: 'Moved Archive',
    root_path: '/tmp/moved-archive',
    last_opened_at: '2026-05-01T12:00:00Z',
    last_active_story_id: 'story-main',
    last_active_document_id: 'chapter-1',
    last_workspace_mode: 'files',
    missing: true,
    word_count: 100,
    story_count: 1,
    active_branch: 'local',
  },
];

/**
 * Covers the behavior where the app summarizes real and missing recent projects for the home list.
 */
it('summarizes real and missing recent projects for the home list', () => {
  expect(summarizeRecentProjects(recentProjects)).toEqual({
    total: 2,
    available: 1,
    missing: 1,
    newestProjectName: 'Latest Draft',
  });
  expect(removeRecentProjectFromList(recentProjects, '/tmp/moved-archive')).toHaveLength(1);
});

/**
 * Covers the behavior where the app renders a manageable recent-project list with open, locate, and remove actions.
 */
it('renders a manageable recent-project list with open, locate, and remove actions', () => {
  const onOpenProject = vi.fn();
  const onOpenRecentProject = vi.fn();
  const onRemoveRecentProject = vi.fn();

  render(
    <StartFromHomeView
      recentProjects={recentProjects}
      onOpenProject={onOpenProject}
      onOpenRecentProject={onOpenRecentProject}
      onRemoveRecentProject={onRemoveRecentProject}
      onNewStory={() => undefined}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: /^open$/i }));
  expect(onOpenRecentProject).toHaveBeenCalledWith('/tmp/latest-draft');

  fireEvent.click(screen.getByRole('button', { name: /locate/i }));
  expect(onOpenProject).toHaveBeenCalledTimes(1);

  fireEvent.click(screen.getByTitle('Remove Moved Archive from Recent Projects'));
  expect(onRemoveRecentProject).toHaveBeenCalledWith('/tmp/moved-archive');
});
