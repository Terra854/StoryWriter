/**
 * Tests Remove recent project behavior for the home feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app home and project entry frontend behavior for Remove Recent Project.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StartFromHomeView } from './start-from-home';
import {
  projectCanBeRemovedFromRecents,
  removeRecentProjectStatusLabel,
} from './remove-recent-project.store';
import type { StartFromHomeRecentProject } from './start-from-home.types';

/**
 * Stores the project value used by the Remove recent project workflow.
 */
const project: StartFromHomeRecentProject = {
  project_id: 'project-remove',
  name: 'Remove Me',
  root_path: '/tmp/remove-me',
  last_opened_at: new Date().toISOString(),
  last_active_story_id: null,
  last_active_document_id: null,
  last_workspace_mode: 'files',
  missing: false,
  word_count: 50,
  story_count: 1,
  active_branch: 'local',
};

/**
 * Covers the behavior where the app describes remove-recent behavior as reference-only.
 */
it('describes remove-recent behavior as reference-only', () => {
  expect(projectCanBeRemovedFromRecents(project)).toBe(true);
  expect(removeRecentProjectStatusLabel(true)).toBe(
    'Removed from Recent Projects. Project files were not deleted.',
  );
  expect(removeRecentProjectStatusLabel(false)).toBe(
    'Removed missing project from Recent Projects.',
  );
});

/**
 * Covers the behavior where the app calls the remove handler without opening the project.
 */
it('calls the remove handler without opening the project', () => {
  const onOpenRecentProject = vi.fn();
  const onRemoveRecentProject = vi.fn();

  render(
    <StartFromHomeView
      recentProjects={[project]}
      onOpenProject={() => undefined}
      onOpenRecentProject={onOpenRecentProject}
      onRemoveRecentProject={onRemoveRecentProject}
      onNewStory={() => undefined}
    />,
  );

  fireEvent.click(screen.getByTitle('Remove Remove Me from Recent Projects'));

  expect(onRemoveRecentProject).toHaveBeenCalledWith('/tmp/remove-me');
  expect(onOpenRecentProject).not.toHaveBeenCalled();
});
