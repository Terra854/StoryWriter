/**
 * Covers the Keyboard shortcuts workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterHome, StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

vi.mock('../../src/shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({
    value,
    onChange,
    ariaLabel,
  }: {
    value: string;
    onChange: (value: string) => void;
    ariaLabel: string;
  }) => (
    <textarea
      aria-label={ariaLabel}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

/**
 * Stores the workspace value used by the Keyboard shortcuts workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Shortcut Project',
  root_path: '/tmp/shortcut-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Shortcut Project',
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
    {
      id: 'chapter-2',
      story_id: 'story-main',
      title: 'Chapter 2',
      kind: 'chapter',
      status: 'draft',
      content_path: 'stories/story-main/manuscript/chapter-2.md',
      metadata_path: 'stories/story-main/manuscript/chapter-2.json',
      display_order: 1,
      word_count: 3,
      scene_count: 1,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
};

/**
 * Stores the open Document Tabs value used by the Keyboard shortcuts workflow.
 */
const openDocumentTabs = [
  {
    id: 'story-main:chapter-1',
    storyId: 'story-main',
    documentId: 'chapter-1',
    title: 'Chapter 1',
    content: 'Original text',
    savedTitle: 'Chapter 1',
    savedContent: 'Original text',
    wordCount: 2,
    sceneCount: 0,
    lastSavedAt: null,
    dirty: true,
    saving: false,
  },
  {
    id: 'story-main:chapter-2',
    storyId: 'story-main',
    documentId: 'chapter-2',
    title: 'Chapter 2',
    content: '# Scene\n\nChanged text',
    savedTitle: 'Chapter 2',
    savedContent: '# Scene',
    wordCount: 3,
    sceneCount: 1,
    lastSavedAt: null,
    dirty: true,
    saving: false,
  },
];

/**
 * Renders or coordinates render Shortcut Workspace for the Keyboard shortcuts UI flow.
 */
function renderShortcutWorkspace(overrides = {}) {
  return renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Shortcut Project', path: '/tmp/shortcut-project' }}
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
      dirtyDocumentCount={2}
      openDocumentTabs={openDocumentTabs}
      activeDocumentTabId="story-main:chapter-1"
      {...overrides}
    />,
  );
}

/**
 * Covers the behavior where the app executes common workspace shortcuts through the same actions as visible commands.
 */
it('executes common workspace shortcuts through the same actions as visible commands', async () => {
  const onSaveDocument = vi.fn().mockResolvedValue(true);
  const onSaveAllDocuments = vi.fn().mockResolvedValue(true);
  const onOpenDocument = vi.fn();

  const { container } = renderShortcutWorkspace({
    onSaveDocument,
    onSaveAllDocuments,
    onOpenDocument,
  });

  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  expect(screen.getByPlaceholderText(/type a command/i)).toBeInTheDocument();

  fireEvent.keyDown(window, { key: 'Escape' });
  fireEvent.keyDown(window, { key: 's', ctrlKey: true });
  await waitFor(() => expect(onSaveDocument).toHaveBeenCalledTimes(1));
  expect(await screen.findByText('Saved Chapter 1')).toBeInTheDocument();

  fireEvent.keyDown(window, { key: 'S', ctrlKey: true, shiftKey: true });
  await waitFor(() => expect(onSaveAllDocuments).toHaveBeenCalledTimes(1));

  fireEvent.keyDown(window, { key: 'Tab', ctrlKey: true });
  expect(onOpenDocument).toHaveBeenCalledWith('story-main', 'chapter-2');

  onOpenDocument.mockClear();
  fireEvent.keyDown(screen.getByLabelText('Document title'), {
    key: 'ISO_Left_Tab',
    ctrlKey: true,
    shiftKey: true,
  });
  expect(onOpenDocument).toHaveBeenCalledWith('story-main', 'chapter-2');

  fireEvent.keyDown(window, { key: '.', ctrlKey: true });
  expect(container.querySelector('.app.focus-mode')).toBeInTheDocument();

  fireEvent.keyDown(window, { key: ',', ctrlKey: true });
  expect(screen.getByRole('dialog', { name: 'Settings' })).toBeInTheDocument();
});

/**
 * Covers the behavior where the app opens the command palette from home with the displayed shortcut.
 */
it('opens the command palette from home with the displayed shortcut', () => {
  renderApp(
    <StoryWriterHome
      recentProjects={[]}
      onOpenProject={() => undefined}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
    />,
  );

  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  expect(screen.getByPlaceholderText(/type a command/i)).toBeInTheDocument();
});
