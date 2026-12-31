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

  fireEvent.keyDown(screen.getByPlaceholderText(/type a command/i), { key: 'Escape' });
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

/** A real capture listener must respect the dialog before React's bubbling handlers run. */
it('keeps planning, nested prompts and local text editing isolated from manuscript commands', () => {
  const save = vi.fn();
  const saveAll = vi.fn();
  const quit = vi.fn();
  const { container } = renderShortcutWorkspace({
    onSaveDocument: save,
    onSaveAllDocuments: saveAll,
    onQuit: quit,
  });
  const modal = document.createElement('dialog');
  modal.open = true;
  modal.className = 'planning-shell';
  modal.innerHTML = '<input aria-label="Thread title"><button>Close plan</button>';
  document.body.append(modal);
  try {
    const input = modal.querySelector('input')!;
    input.focus();
    for (const key of ['s', 'k', ',', '.', '/', 'o', 'n', 'f', 'w', 'Enter', 'r']) {
      expect(fireEvent.keyDown(input, { key, ctrlKey: true })).toBe(false);
    }
    expect(fireEvent.keyDown(input, { key: 'S', ctrlKey: true, shiftKey: true })).toBe(false);
    for (const key of ['a', 'z', 'c', 'x', 'v']) {
      expect(fireEvent.keyDown(input, { key, ctrlKey: true })).toBe(true);
    }
    expect(screen.queryByRole('dialog', { name: 'Command palette' })).toBeNull();
    expect(screen.queryByRole('dialog', { name: 'Settings' })).toBeNull();
    expect(container.querySelector('.focus-mode')).toBeNull();
    expect(save).not.toHaveBeenCalled();
    expect(saveAll).not.toHaveBeenCalled();
    expect(quit).not.toHaveBeenCalled();
    const nested = document.createElement('div');
    nested.dataset.planFocus = '';
    nested.innerHTML = '<button>Keep editing</button><button>Discard</button>';
    modal.append(nested);
    const [first, last] = nested.querySelectorAll('button');
    last.focus();
    expect(fireEvent.keyDown(last, { key: 'Tab' })).toBe(false);
    expect(first).toHaveFocus();
    fireEvent.keyDown(first, { key: 'Tab', shiftKey: true });
    expect(last).toHaveFocus();
    // A stale focus target behind a prompt cannot dispatch a manuscript save.
    expect(
      fireEvent.keyDown(screen.getByLabelText('Document title'), { key: 's', ctrlKey: true }),
    ).toBe(false);
    expect(save).not.toHaveBeenCalled();
  } finally {
    modal.remove();
  }
});

it('wraps palette focus, ignores composition and returns to the same editing control', () => {
  const save = vi.fn();
  renderShortcutWorkspace({ onSaveDocument: save });
  const title = screen.getByLabelText('Document title');
  title.focus();
  fireEvent.keyDown(title, { key: 'k', ctrlKey: true, isComposing: true });
  expect(screen.queryByRole('dialog', { name: 'Command palette' })).toBeNull();
  fireEvent.keyDown(title, { key: 'k', ctrlKey: true });
  const commands = screen.getByRole('combobox', { name: 'Search commands' });
  expect(commands).toHaveFocus();
  expect(fireEvent.keyDown(commands, { key: 'Tab', shiftKey: true })).toBe(false);
  expect(commands).toHaveFocus();
  fireEvent.change(commands, { target: { value: 'save document' } });
  fireEvent.keyDown(commands, { key: 'Enter', isComposing: true });
  fireEvent.keyDown(commands, { key: 'Escape', keyCode: 229 });
  expect(commands).toHaveFocus();
  expect(save).not.toHaveBeenCalled();
  fireEvent.keyDown(commands, { key: 'Escape' });
  expect(title).toHaveFocus();
});

it('opens Home shortcuts by key and Help menu, keeps Settings local and explains the offline guide', () => {
  const openProject = vi.fn();
  renderApp(
    <StoryWriterHome
      recentProjects={[]}
      onOpenProject={openProject}
      onOpenRecentProject={vi.fn()}
      onNewStory={vi.fn()}
    />,
  );
  fireEvent.keyDown(window, { key: '/', ctrlKey: true });
  expect(screen.getByText(/Shortcuts are read-only/)).toBeVisible();
  const search = screen.getByRole('textbox', { name: 'Search settings' });
  expect(search).toHaveFocus();
  fireEvent.change(search, { target: { value: 'editor' } });
  fireEvent.keyDown(search, { key: 'o', ctrlKey: true });
  fireEvent.keyDown(search, { key: 'k', ctrlKey: true });
  expect(openProject).not.toHaveBeenCalled();
  expect(screen.queryByRole('dialog', { name: 'Command palette' })).toBeNull();
  fireEvent.keyDown(search, { key: 'Escape' });
  fireEvent.click(screen.getByText('Help', { exact: true }));
  fireEvent.click(screen.getByText('Keyboard shortcuts', { exact: true }));
  expect(screen.getByText(/Shortcuts are read-only/)).toBeVisible();
  fireEvent.click(screen.getByRole('button', { name: 'Close settings' }));
  fireEvent.click(screen.getByText('Help', { exact: true }));
  fireEvent.click(screen.getByText('Getting started', { exact: true }));
  const guide = screen.getByRole('dialog', { name: 'Getting started' });
  expect(guide).toHaveTextContent(/backup/i);
  expect(guide).toHaveTextContent(/planning/i);
  expect(guide).toHaveTextContent(/review/i);
  expect(guide).toHaveTextContent(/draft/i);
  fireEvent.keyDown(screen.getByRole('button', { name: 'Close guide' }), { key: 'Escape' });
  expect(guide).not.toBeInTheDocument();
});

it('gives manual accessibility guidance without reporting an invented audit', () => {
  renderShortcutWorkspace();
  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  const input = screen.getByRole('combobox', { name: 'Search commands' });
  fireEvent.change(input, { target: { value: 'Accessibility Basics' } });
  fireEvent.keyDown(input, { key: 'Enter' });
  const guide = screen.getByRole('dialog', { name: 'Accessibility basics' });
  expect(guide).toHaveTextContent(/manual/i);
  expect(guide).not.toHaveTextContent(/\d+ pass|\d+ warning|\d+ failure/i);
});
