/**
 * Covers the Empty states workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the empty Workspace value used by the Empty states workflow.
 */
const emptyWorkspace = {
  project_id: 'project-empty',
  project_name: 'Empty Project',
  root_path: '/tmp/empty-project',
  active_story_id: null,
  active_document_id: null,
  stories: [],
  documents: [],
  world_categories: [],
  world_entries: [],
};

/**
 * Covers the behavior where the app shows actionable empty states instead of placeholder project content.
 */
it('shows actionable empty states instead of placeholder project content', () => {
  const onCreateStory = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-empty', name: 'Empty Project', path: '/tmp/empty-project' }}
      workspace={emptyWorkspace}
      activeDocument={null}
      documentContent=""
      onCreateStory={onCreateStory}
    />,
  );

  expect(screen.getByText('No stories yet')).toBeInTheDocument();
  expect(screen.getByText('Create a story to start building this project.')).toBeInTheDocument();
  expect(
    screen.getByText(
      'Add a category before creating characters, locations, factions, or other world entries.',
    ),
  ).toBeInTheDocument();

  fireEvent.click(screen.getAllByRole('button', { name: 'New story' }).at(-1)!);
  expect(screen.getByRole('heading', { name: 'New story' })).toBeInTheDocument();
});
