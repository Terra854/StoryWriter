/**
 * Tests Open existing project behavior for the home feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app home and project entry frontend behavior for Open Existing Project.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { OpenExistingProjectStatus } from './open-existing-project';

/**
 * Covers the behavior where the app shows which recent project is being opened.
 */
it('shows which recent project is being opened', () => {
  render(
    <OpenExistingProjectStatus
      project={{
        project_id: 'project-id',
        name: 'Opened Project',
        root_path: '/tmp/opened',
        last_opened_at: new Date().toISOString(),
        last_active_story_id: 'story-main',
        last_active_document_id: 'chapter-1',
        last_workspace_mode: 'files',
        missing: false,
        word_count: 0,
        story_count: 1,
        active_branch: 'local',
      }}
    />,
  );

  expect(screen.getByText('Opening Opened Project')).toBeInTheDocument();
});
