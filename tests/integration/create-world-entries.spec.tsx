/**
 * Covers the Create world entries workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Create world entries workflow.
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
  world_categories: [
    {
      id: 'cat_character',
      project_id: 'project-1',
      name: 'Character',
      plural_name: 'Characters',
      icon_key: 'user',
      accent_color: '#d8a76f',
      display_order: 1,
      default_open: true,
    },
  ],
  world_entries: [],
};

/**
 * Covers the behavior where the app creates world entries from a real project category.
 */
it('creates world entries from a real project category', async () => {
  const onCreateWorldEntry = vi.fn().mockResolvedValue({ id: 'entry_lyra' });

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'World Project', path: '/tmp/world-project' }}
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
      onCreateWorldEntry={onCreateWorldEntry}
    />,
  );

  fireEvent.click(screen.getByText('New character...'));
  fireEvent.change(screen.getByLabelText('Name'), { target: { value: 'Lyra' } });
  fireEvent.change(screen.getByLabelText('Summary'), { target: { value: 'Bell listener.' } });
  fireEvent.click(screen.getByRole('button', { name: /create entry/i }));

  await waitFor(() => {
    expect(onCreateWorldEntry).toHaveBeenCalledWith(
      {
        categoryId: 'cat_character',
        name: 'Lyra',
        status: 'draft',
        summary: 'Bell listener.',
      },
      {
        expected_project_id: 'project-1',
        expected_root: '/physical/world-project',
        expected_disk_version: 'catalog-before',
      },
    );
  });
});

/**
 * Covers the behavior where the app confirms before deleting a world entry from the sidebar.
 */
it.each([
  { dirty: true, title: 'Lyra' },
  { dirty: false, title: 'Renamed elsewhere' },
  { dirty: false, title: 'Lyra' },
])(
  'checks notes and current identity before deleting (dirty = $dirty, title = $title)',
  async ({ dirty, title }) => {
    const onDeleteWorldEntry = vi.fn();
    const guard = {
      expected_project_id: 'project-1',
      expected_root: '/physical/world-project',
      expected_disk_version: 'three-files',
    };
    const preview = vi.fn().mockResolvedValue({ title, guard, factCount: 3 });
    const workspaceWithEntry = {
      ...workspace,
      world_entries: [
        {
          id: 'entry_lyra',
          project_id: 'project-1',
          category_id: 'cat_character',
          name: 'Lyra',
          aliases: [],
          status: 'draft',
          summary: '',
          notes_path: 'world/entries/entry_lyra.md',
          pinned: false,
        },
      ],
    };

    renderApp(
      <StoryWriterWorkspace
        project={{ id: 'project-1', name: 'World Project', path: '/tmp/world-project' }}
        workspace={workspaceWithEntry}
        activeDocument={{
          story_id: 'world-entry',
          document_id: 'entry_lyra',
          title: 'Lyra',
          content: '',
          word_count: 0,
          scene_count: 0,
          last_saved_at: null,
        }}
        documentContent=""
        documentDirty={dirty}
        onPreviewWorldEntryDelete={preview}
        onDeleteWorldEntry={onDeleteWorldEntry}
      />,
    );

    fireEvent.click(screen.getByLabelText('Delete Lyra'));

    if (dirty) {
      expect(preview).not.toHaveBeenCalled();
      expect(screen.getByText(/Save your changes or close the edited tabs/)).toBeInTheDocument();
      expect(screen.queryByRole('dialog', { name: 'Delete world entry?' })).not.toBeInTheDocument();
      expect(onDeleteWorldEntry).not.toHaveBeenCalled();
      return;
    }

    if (title !== 'Lyra') {
      expect(await screen.findByText(/Refresh the world library/)).toBeInTheDocument();
      expect(screen.queryByRole('dialog', { name: 'Delete world entry?' })).not.toBeInTheDocument();
      expect(onDeleteWorldEntry).not.toHaveBeenCalled();
      return;
    }

    const dialog = await screen.findByRole('dialog', { name: 'Delete world entry?' });
    expect(preview).toHaveBeenCalledWith('entry_lyra');
    expect(dialog).toHaveTextContent('3 saved facts');
    expect(dialog).toHaveTextContent(
      'Delete "Lyra"? Recover the saved copy from Story → Restore deleted work.',
    );
    expect(onDeleteWorldEntry).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole('button', { name: 'Delete entry' }));
    expect(onDeleteWorldEntry).toHaveBeenCalledWith('entry_lyra', guard);
  },
);
