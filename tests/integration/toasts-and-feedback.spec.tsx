/**
 * Covers the Toasts and feedback workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

vi.mock('../../src/shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({ value, ariaLabel }: { value: string; ariaLabel: string }) => (
    <textarea aria-label={ariaLabel} value={value} readOnly />
  ),
}));

/**
 * Stores the workspace value used by the Toasts and feedback workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Feedback Project',
  root_path: '/tmp/feedback-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Feedback Project',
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
      word_count: 2,
      scene_count: 0,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
};

/**
 * Covers the behavior where the app shows concise success and disabled-action feedback from real workspace actions.
 */
it('shows concise success and disabled-action feedback from real workspace actions', async () => {
  const onSaveDocument = vi.fn().mockResolvedValue(true);

  const { unmount } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Feedback Project', path: '/tmp/feedback-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Original text',
        word_count: 2,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent="Original text"
      documentDirty
      dirtyDocumentCount={0}
      onSaveDocument={onSaveDocument}
    />,
  );

  fireEvent.keyDown(window, { key: 's', ctrlKey: true });
  await waitFor(() => expect(onSaveDocument).toHaveBeenCalledTimes(1));
  expect(await screen.findByText('Saved Chapter 1')).toBeInTheDocument();

  unmount();
  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Feedback Project', path: '/tmp/feedback-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Original text',
        word_count: 2,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent="Original text"
      documentDirty={false}
      dirtyDocumentCount={0}
      onSaveDocument={onSaveDocument}
    />,
  );

  fireEvent.keyDown(window, { key: 'S', ctrlKey: true, shiftKey: true });
  expect(await screen.findByText('There are no unsaved document changes.')).toBeInTheDocument();
});
