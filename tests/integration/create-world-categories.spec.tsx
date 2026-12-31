/**
 * Covers the Create world categories workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Create world categories workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'World Project',
  root_path: '/tmp/world-project',
  resolved_root: '/physical/world-project',
  world_categories_version: 'catalog-before',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'World Project',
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
      content_path: '',
      metadata_path: '',
      display_order: 0,
      word_count: 0,
      scene_count: 0,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
  world_categories: [],
  world_entries: [],
};

/**
 * Covers the behavior where the app creates editable world category drafts from the workspace sidebar.
 */
it('creates editable world category drafts from the workspace sidebar', async () => {
  const onSaveWorldCategories = vi.fn().mockResolvedValue(undefined);

  const renderWorkspace = (catalog = workspace) => (
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'World Project', path: '/tmp/world-project' }}
      workspace={catalog}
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
      onSaveWorldCategories={onSaveWorldCategories}
    />
  );
  const view = renderApp(renderWorkspace());

  fireEvent.click(screen.getByText('Add category…'));
  fireEvent.change(screen.getByDisplayValue('New category'), { target: { value: 'Deity' } });
  fireEvent.change(screen.getByDisplayValue('NEW CATEGORY'), { target: { value: 'DEITIES' } });
  // Another workspace projection must not reset the draft or replace its precondition.
  view.rerender(
    renderWorkspace({ ...workspace, world_categories: [], world_categories_version: 'refreshed' }),
  );
  expect(screen.getByDisplayValue('Deity')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: /save categories/i }));

  await waitFor(() => {
    expect(onSaveWorldCategories).toHaveBeenCalledWith(
      [
        expect.objectContaining({
          name: 'Deity',
          plural_name: 'DEITIES',
        }),
      ],
      {
        expected_project_id: 'project-1',
        expected_root: '/physical/world-project',
        expected_disk_version: 'catalog-before',
      },
    );
  });
});
