/**
 * Covers the Create chapters workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Create chapters workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Chapter Project',
  root_path: '/tmp/chapter-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Chapter Project',
      kind: 'novel',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
      display_order: 0,
    },
  ],
  documents: [
    {
      id: 'chapter-1',
      story_id: 'story-main',
      title: 'Chapter 1',
      kind: 'chapter',
      status: 'draft',
      content_path: 'stories/story-main/manuscript/chapter-1.md',
      metadata_path: 'stories/story-main/manuscript/chapter-1.json',
      display_order: 0,
      word_count: 0,
      scene_count: 0,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
};

/**
 * Covers the behavior where the app opens the real create-chapter workflow from the workspace menu.
 */
it('opens the real create-chapter workflow from the workspace menu', async () => {
  const onCreateChapter = vi.fn().mockResolvedValue(undefined);

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Chapter Project', path: '/tmp/chapter-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentContent=""
      onCreateChapter={onCreateChapter}
    />,
  );

  fireEvent.click(screen.getByText('File'));
  fireEvent.click(screen.getByText('New chapter'));
  fireEvent.change(screen.getByLabelText('Chapter title'), { target: { value: 'Chapter 2' } });
  fireEvent.click(screen.getByRole('button', { name: /create chapter/i }));

  await waitFor(() => {
    expect(onCreateChapter).toHaveBeenCalledWith({
      storyId: 'story-main',
      title: 'Chapter 2',
      kind: 'Chapter',
      status: 'Draft',
    });
  });
});

/**
 * Covers the behavior where the app opens the create-chapter workflow from a specific story in the sidebar.
 */
it('opens the create-chapter workflow from a specific story in the sidebar', async () => {
  const onCreateChapter = vi.fn().mockResolvedValue(undefined);
  const multiStoryWorkspace = {
    ...workspace,
    stories: [
      ...workspace.stories,
      {
        id: 'story-side',
        project_id: 'project-1',
        name: 'Side Story',
        kind: 'novella',
        status: 'outline',
        logline: '',
        timeline_anchor: null,
        display_order: 1,
      },
    ],
    documents: [
      ...workspace.documents,
      {
        id: 'chapter-side-1',
        story_id: 'story-side',
        title: 'Opening',
        kind: 'chapter',
        status: 'draft',
        content_path: 'stories/story-side/manuscript/chapter-side-1.md',
        metadata_path: 'stories/story-side/manuscript/chapter-side-1.json',
        display_order: 0,
        word_count: 0,
        scene_count: 0,
        created_at: '2026-01-01T00:00:00Z',
        updated_at: '2026-01-01T00:00:00Z',
        last_saved_at: null,
      },
    ],
  };

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Chapter Project', path: '/tmp/chapter-project' }}
      workspace={multiStoryWorkspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentContent=""
      onCreateChapter={onCreateChapter}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'New chapter in Side Story' }));
  expect(screen.getByText('in Side Story')).toBeInTheDocument();
  fireEvent.change(screen.getByLabelText('Chapter title'), { target: { value: 'Second opening' } });
  fireEvent.click(screen.getByRole('button', { name: /create chapter/i }));

  await waitFor(() => {
    expect(onCreateChapter).toHaveBeenCalledWith({
      storyId: 'story-side',
      title: 'Second opening',
      kind: 'Chapter',
      status: 'Draft',
    });
  });
});
