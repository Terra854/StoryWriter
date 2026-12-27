/**
 * Covers the Edit world entries workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

// Keep the separate fact-review read local, just like the workspace metadata read.
vi.mock('../../src/features/world/edit-world-entries.api', () => ({
  readWorldEntry: async () => details,
}));

vi.mock('../../src/shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({
    value,
    onChange,
    ariaLabel,
    className,
  }: {
    value: string;
    onChange: (value: string) => void;
    ariaLabel: string;
    className?: string;
  }) => (
    <textarea
      aria-label={ariaLabel}
      className={className}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

/**
 * Stores the workspace value used by the Edit world entries workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'World Project',
  root_path: '/tmp/world-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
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
  world_entries: [
    {
      id: 'entry_lyra',
      project_id: 'project-1',
      category_id: 'cat_character',
      name: 'Lyra',
      aliases: [],
      status: 'draft',
      summary: 'Bell listener.',
      notes_path: 'world/entries/entry_lyra.md',
      pinned: false,
    },
  ],
};

/**
 * Stores the details value used by the Edit world entries workflow.
 */
const details = {
  entry: { ...workspace.world_entries[0], aliases: ['Listener'] },
  notes: '# Lyra\n',
  facts: [{ id: 'fact_1', predicate: 'role', value: 'listener' }],
  workspace,
};

/**
 * Covers the behavior where the app opens world notes in a document tab and keeps metadata separate from guarded fact review.
 */
it('opens world notes in a document tab and keeps metadata separate from guarded fact review', async () => {
  const onReadWorldEntry = vi.fn().mockResolvedValue(details);
  const onOpenWorldEntryDocument = vi.fn();

  const { rerender } = renderApp(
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
      onReadWorldEntry={onReadWorldEntry}
      onOpenWorldEntryDocument={onOpenWorldEntryDocument}
    />,
  );

  fireEvent.click(screen.getByText('Lyra'));

  expect(onOpenWorldEntryDocument).toHaveBeenCalledWith('entry_lyra');

  rerender(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'World Project', path: '/tmp/world-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'world-entry',
        document_id: 'entry_lyra',
        title: 'Lyra',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentTitle="Lyra"
      documentContent=""
      openDocumentTabs={[
        {
          id: 'world-entry:entry_lyra',
          kind: 'worldEntry',
          storyId: null,
          documentId: null,
          entryId: 'entry_lyra',
          title: 'Lyra',
          content: '',
          savedTitle: 'Lyra',
          savedContent: '',
          wordCount: 0,
          sceneCount: 0,
          lastSavedAt: null,
          dirty: false,
          saving: false,
        },
      ]}
      activeDocumentTabId="world-entry:entry_lyra"
      onReadWorldEntry={onReadWorldEntry}
      onOpenWorldEntryDocument={onOpenWorldEntryDocument}
    />,
  );

  await waitFor(() => {
    expect(onReadWorldEntry).toHaveBeenCalledWith('entry_lyra');
  });
  expect(await screen.findByText('Bell listener.')).toBeInTheDocument();
  expect(screen.queryByText('Document preview')).not.toBeInTheDocument();
  expect(screen.queryByText(/aliases/i)).not.toBeInTheDocument();
  expect(await screen.findByRole('region', {name:'World fact review'})).toBeInTheDocument();
  expect(await screen.findByText('role: listener')).toBeInTheDocument();
  // This historical response has no disk version. The proposal must remain disabled.
  expect(screen.getByRole('button', {name: 'Propose fact'})).toBeDisabled();
  expect(screen.queryByLabelText('Category')).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Status')).not.toBeInTheDocument();
  expect(screen.queryByText('Ask AI to propose edits')).not.toBeInTheDocument();
});
