/**
 * Covers the Command palette workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Command palette workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Palette Project',
  root_path: '/tmp/palette-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Palette Project',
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
      word_count: 4,
      scene_count: 1,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
};

/**
 * Covers the behavior where the app opens the command palette, searches, and executes an enabled command.
 */
it('opens the command palette, searches, and executes an enabled command', () => {
  const onSaveDocument = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Palette Project', path: '/tmp/palette-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'one two three four',
        word_count: 4,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentContent="one two three four"
      documentDirty
      onSaveDocument={onSaveDocument}
    />,
  );

  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  fireEvent.change(screen.getByPlaceholderText(/type a command/i), {
    target: { value: 'save' },
  });
  fireEvent.click(screen.getByText('Save Document'));

  expect(onSaveDocument).toHaveBeenCalledTimes(1);
  expect(screen.queryByText('Continue the scene')).not.toBeInTheDocument();
});
