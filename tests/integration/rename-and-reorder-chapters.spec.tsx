/**
 * Covers the Rename and reorder chapters workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Rename and reorder chapters workflow.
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
    {
      id: 'chapter-2',
      story_id: 'story-main',
      title: 'Chapter 2',
      kind: 'chapter',
      status: 'draft',
      content_path: 'stories/story-main/manuscript/chapter-2.md',
      metadata_path: 'stories/story-main/manuscript/chapter-2.json',
      display_order: 1,
      word_count: 0,
      scene_count: 0,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
};

/**
 * Renders or coordinates render Workspace for the Rename and reorder chapters UI flow.
 */
function renderWorkspace(overrides = {}) {
  return renderApp(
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
      activeDocumentTabId="story-main:chapter-1"
      {...overrides}
    />,
  );
}

/**
 * Covers the behavior where the app renames the active chapter from the story menu.
 */
it('renames the active chapter from the story menu', async () => {
  const onRenameChapter = vi.fn().mockResolvedValue(undefined);

  renderWorkspace({ onRenameChapter });

  fireEvent.click(screen.getByText('Story'));
  fireEvent.click(screen.getByText('Rename chapter…'));
  fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Opening Turn' } });
  fireEvent.click(screen.getByRole('button', { name: 'Rename chapter' }));

  await waitFor(() => {
    expect(onRenameChapter).toHaveBeenCalledWith({
      storyId: 'story-main',
      documentId: 'chapter-1',
      title: 'Opening Turn',
    });
  });
});

/**
 * Covers the behavior where the app reorders chapters by dragging a sidebar chapter row.
 */
it('reorders chapters by dragging a sidebar chapter row', async () => {
  const onReorderChapters = vi.fn().mockResolvedValue(undefined);

  renderWorkspace({ onReorderChapters });

  const draggedRow = screen.getByLabelText('Drag Chapter 2');
  const targetRow = screen.getByLabelText('Drag Chapter 1');
  const dataTransfer = {
    effectAllowed: '',
    dropEffect: '',
    setData: vi.fn(),
  };

  fireEvent.dragStart(draggedRow, { dataTransfer });
  fireEvent.dragOver(targetRow, { dataTransfer });
  fireEvent.drop(targetRow, { dataTransfer });

  await waitFor(() => {
    expect(onReorderChapters).toHaveBeenCalledWith({
      storyId: 'story-main',
      orderedDocumentIds: ['chapter-2', 'chapter-1'],
    });
  });
});
