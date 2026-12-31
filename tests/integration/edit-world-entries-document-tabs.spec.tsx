/**
 * Covers the Edit world entries document tabs workflow at the React integration layer. These
 * tests document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import * as client from '../../src/shared/api/tauriClient';
import { renderApp } from './renderApp';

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
 * Stores the workspace value used by the Edit world entries document tabs workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'World Project',
  root_path: '/tmp/world-project',
  active_story_id: null,
  active_document_id: null,
  active_tab_id: 'world-entry:entry_home',
  open_tabs: [
    {
      id: 'world-entry:entry_home',
      kind: 'world_entry',
      story_id: '',
      document_id: '',
      entry_id: 'entry_home',
    },
  ],
  tabs_initialized: true,
  stories: [],
  documents: [],
  world_categories: [
    {
      id: 'cat_location',
      project_id: 'project-1',
      name: 'Location',
      plural_name: 'Locations',
      icon_key: 'globe',
      accent_color: '#8bd5ca',
      display_order: 1,
      default_open: true,
    },
  ],
  world_entries: [
    {
      id: 'entry_home',
      project_id: 'project-1',
      category_id: 'cat_location',
      name: 'Home',
      aliases: [],
      status: 'draft',
      summary: 'Primary location.',
      notes_path: 'world/entries/entry_home.md',
      pinned: false,
    },
  ],
};

/**
 * Stores the open Document Tabs value used by the Edit world entries document tabs workflow.
 */
const openDocumentTabs = [
  {
    id: 'world-entry:entry_home',
    kind: 'worldEntry',
    storyId: null,
    documentId: null,
    entryId: 'entry_home',
    title: 'Home',
    content: '# Home\n\nA direct worldbuilding document.',
    savedTitle: 'Home',
    savedContent: '# Home',
    wordCount: 5,
    sceneCount: 1,
    lastSavedAt: null,
    dirty: true,
    saving: false,
  },
];

/**
 * Stores the workspace With Story value used by the Edit world entries document tabs workflow.
 */
const workspaceWithStory = {
  ...workspace,
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Test Story',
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
      word_count: 10,
      scene_count: 1,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
};

/**
 * Stores the manuscript Tab value used by the Edit world entries document tabs workflow.
 */
const manuscriptTab = {
  id: 'story-main:chapter-1',
  kind: 'manuscript',
  storyId: 'story-main',
  documentId: 'chapter-1',
  entryId: null,
  title: 'Chapter 1',
  content: '# Chapter 1',
  savedTitle: 'Chapter 1',
  savedContent: '# Chapter 1',
  wordCount: 10,
  sceneCount: 1,
  lastSavedAt: null,
  dirty: false,
  saving: false,
};

/**
 * Covers the behavior where the app edits an active world entry tab through the main manuscript editor controls.
 */
it('edits an active world entry tab through the main manuscript editor controls', () => {
  const onTitleChange = vi.fn();
  const onDocumentChange = vi.fn();
  const onSaveDocument = vi.fn();

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'World Project', path: '/tmp/world-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'world-entry',
        document_id: 'entry_home',
        title: 'Home',
        content: '# Home\n\nA direct worldbuilding document.',
        word_count: 5,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentTitle="Home"
      documentContent={'# Home\n\nA direct worldbuilding document.'}
      documentDirty
      openDocumentTabs={openDocumentTabs}
      activeDocumentTabId="world-entry:entry_home"
      onDocumentTitleChange={onTitleChange}
      onDocumentChange={onDocumentChange}
      onSaveDocument={onSaveDocument}
    />,
  );

  fireEvent.change(screen.getByLabelText('Document title'), { target: { value: 'Home Revised' } });
  fireEvent.change(screen.getByLabelText('Manuscript editor'), {
    target: { value: '# Home Revised\n\nWorld notes edited directly.' },
  });
  fireEvent.keyDown(window, { key: 's', ctrlKey: true });

  expect(container.querySelector('.tabs .tab.active')).toHaveTextContent('Home');
  expect(container.querySelector('.world-entry-row.dirty .modified-dot')).toBeInTheDocument();
  expect(onTitleChange).toHaveBeenCalledWith('Home Revised');
  expect(onDocumentChange).toHaveBeenCalledWith('# Home Revised\n\nWorld notes edited directly.');
  expect(onSaveDocument).toHaveBeenCalledTimes(1);
  expect(screen.queryByText('Save entry')).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Category')).not.toBeInTheDocument();
});

/** Both entry points share the original tab version and acknowledge only the reviewed identity. */
it('reviews entry details from the context panel and Story menu without opening a second tab', async () => {
  const owner = { ...workspace, resolved_root: '/resolved/project' };
  const entry = owner.world_entries[0];
  const tab = { ...openDocumentTabs[0], dirty: false, diskVersion: 'original' };
  const saved = vi.fn();
  const read = client.invokeCommand;
  const record = {
    entry: { ...entry, aliases: ['Harbour'] },
    workspace: owner,
    disk_version: 'next',
    notes: tab.content,
    facts: [],
  };
  const spy = vi.spyOn(client, 'invokeCommand').mockImplementation(async (command, args) => {
    if (command === 'read_world_tab')
      return { entry, disk_version: 'original', notes: tab.content };
    if (command === 'save_world_metadata') return { state: 'saved', record };
    return read(command, args);
  });
  try {
    renderApp(
      <StoryWriterWorkspace
        project={{ id: owner.project_id, name: owner.project_name, path: owner.root_path }}
        workspace={owner}
        activeDocument={{
          story_id: 'world-entry',
          document_id: entry.id,
          title: entry.name,
          content: tab.content,
          word_count: 5,
          scene_count: 1,
          last_saved_at: null,
        }}
        documentTitle={entry.name}
        documentContent={tab.content}
        openDocumentTabs={[tab]}
        activeDocumentTabId={tab.id}
        onWorldMemorySaved={saved}
      />,
    );
    fireEvent.click(await screen.findByText('Edit entry details'));
    expect(await screen.findByLabelText('Entry name')).toHaveValue('Home');
    fireEvent.click(screen.getByLabelText('Close entry details'));
    fireEvent.click(screen.getByText('Story'));
    expect(screen.queryByText('Ask AI to propose entry edits…')).toBeNull();
    fireEvent.click(screen.getByText('Edit world entry details…'));
    fireEvent.click(await screen.findByText('Add alias'));
    fireEvent.change(screen.getByLabelText('Alias 1'), { target: { value: 'Harbour' } });
    fireEvent.click(screen.getByText('Save details'));
    await waitFor(() => expect(saved).toHaveBeenCalledWith(record, 'original'));
    expect(screen.queryByLabelText('Entry name')).toBeNull();
  } finally {
    spy.mockRestore();
  }
});

/**
 * Covers the behavior where the app shows edited world entry titles in the sidebar before save.
 */
it('shows edited world entry titles in the sidebar before save', () => {
  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'World Project', path: '/tmp/world-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'world-entry',
        document_id: 'entry_home',
        title: 'Home Revised',
        content: '# Home',
        word_count: 1,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentTitle="Home Revised"
      documentContent="# Home"
      documentDirty
      openDocumentTabs={[{ ...openDocumentTabs[0], title: 'Home Revised' }]}
      activeDocumentTabId="world-entry:entry_home"
    />,
  );

  expect(container.querySelector('.world-entry-row .filename')).toHaveTextContent('Home Revised');
  expect(container.querySelector('.world-entry-row.dirty .modified-dot')).toBeInTheDocument();
});

/**
 * Covers the behavior where the app updates context from world entry mode to manuscript mode when switching tabs.
 */
it('updates context from world entry mode to manuscript mode when switching tabs', async () => {
  const { rerender } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'World Project', path: '/tmp/world-project' }}
      workspace={workspaceWithStory}
      activeDocument={{
        story_id: 'world-entry',
        document_id: 'entry_home',
        title: 'Home',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentTitle="Home"
      documentContent=""
      openDocumentTabs={[openDocumentTabs[0], manuscriptTab]}
      activeDocumentTabId="world-entry:entry_home"
    />,
  );

  await waitFor(() => expect(screen.getByText('Primary location.')).toBeInTheDocument());

  rerender(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'World Project', path: '/tmp/world-project' }}
      workspace={workspaceWithStory}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '# Chapter 1',
        word_count: 10,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent="# Chapter 1"
      openDocumentTabs={[openDocumentTabs[0], manuscriptTab]}
      activeDocumentTabId="story-main:chapter-1"
    />,
  );

  expect(screen.getByText('Story Position')).toBeInTheDocument();
  expect(screen.getByText('Linked Mentions')).toBeInTheDocument();
  expect(screen.getByText('AI Context Packet')).toBeInTheDocument();
  expect(screen.queryByText('Primary location.')).not.toBeInTheDocument();
});
