/**
 * Covers the Edit story metadata workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Edit story metadata workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Metadata Project',
  root_path: '/tmp/metadata-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Original Story',
      kind: 'novel',
      status: 'draft',
      logline: 'Old premise.',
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
 * Covers the behavior where the app opens story metadata from the menu and submits updated labels.
 */
it('opens story metadata from the menu and submits updated labels', async () => {
  const onUpdateStoryMetadata = vi.fn().mockResolvedValue(undefined);

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Metadata Project', path: '/tmp/metadata-project' }}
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
      onUpdateStoryMetadata={onUpdateStoryMetadata}
    />,
  );

  fireEvent.click(screen.getByText('Story'));
  fireEvent.click(screen.getByText('Edit story metadata…'));
  fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Renamed Story' } });
  fireEvent.change(screen.getByLabelText('Logline'), { target: { value: 'New premise.' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save story' }));

  await waitFor(() => {
    expect(onUpdateStoryMetadata).toHaveBeenCalledWith({
      storyId: 'story-main',
      name: 'Renamed Story',
      kind: 'novel',
      status: 'draft',
      timelineAnchor: null,
      logline: 'New premise.',
    });
  });
});
