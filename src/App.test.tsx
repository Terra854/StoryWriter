/**
 * Tests App behavior for the StoryWriter feature. The cases describe the expected contract for
 * future changes to preserve.
 */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';

import App from './App';
import { usePrivateDraft, useDraftSession } from './features/workspace/private-drafts';
import { useStartFromHomeStore } from './features/home/start-from-home.store';
import { useAppStore } from './store';

/**
 * Stores the mocks value used by the App workflow.
 */
const mocks = vi.hoisted(() => ({
  askAssistantChat: vi.fn(),
  destroyWindow: vi.fn(),
  detectModelCapabilities: vi.fn(),
  deleteModelProfile: vi.fn(),
  focusProjectDocument: vi.fn(),
  getWorkspaceSummary: vi.fn(),
  listRecentProjects: vi.fn(),
  listModelProfiles: vi.fn(),
  onCloseRequested: vi.fn(),
  openExistingProject: vi.fn(),
  chooseFolder: vi.fn(),
  readActiveDocument: vi.fn(),
  readProjectDocument: vi.fn(),
  saveModelProfile: vi.fn(),
  saveWorkspaceOpenTabs: vi.fn(),
  saveManuscriptText: vi.fn(),
  saveAllResult: vi.fn(),
  beginBatch: vi.fn(),
  listBatches: vi.fn(),
  compareBatch: vi.fn(),
  recordRow: vi.fn(),
  finishBatch: vi.fn(),
  autosaveMode: vi.fn(),
  readWorldEntry: vi.fn(),
  updateWorldEntry: vi.fn(),
  recoverEditorDraft: vi.fn(),
  confirmRecovery: vi.fn(),
  removeRecentProject: vi.fn(),
  setActiveModelProfile: vi.fn(),
}));

vi.mock('./features/editor/save-batch', async (importOriginal) => ({
  ...(await importOriginal<typeof import('./features/editor/save-batch')>()),
  beginSaveBatch: (...args: unknown[]) => mocks.beginBatch(...args),
  listSaveBatches: (...args: unknown[]) => mocks.listBatches(...args),
  compareSaveBatch: (...args: unknown[]) => mocks.compareBatch(...args),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: (...args: unknown[]) => mocks.chooseFolder(...args),
  confirm: (...args: unknown[]) => mocks.confirmRecovery(...args),
}));

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({
    destroy: mocks.destroyWindow,
    onCloseRequested: mocks.onCloseRequested,
  }),
}));

vi.mock('./features/home/start-from-home', () => ({
  StartFromHomeView: ({ onOpenRecentProject }: { onOpenRecentProject: (path: string) => void }) => (
    <button type="button" onClick={() => onOpenRecentProject('/tmp/project')}>
      Open Project
    </button>
  ),
}));

vi.mock('./features/home/create-a-project', () => ({
  CreateProjectDialog: () => null,
}));

vi.mock('./features/home/start-from-home.api', () => ({
  listRecentProjects: (...args: unknown[]) => mocks.listRecentProjects(...args),
  removeRecentProject: (...args: unknown[]) => mocks.removeRecentProject(...args),
}));

vi.mock('./features/home/open-existing-project.api', () => ({
  openExistingProject: (...args: unknown[]) => mocks.openExistingProject(...args),
}));

vi.mock('./features/workspace/projectWorkspace.api', () => ({
  focusProjectDocument: (...args: unknown[]) => mocks.focusProjectDocument(...args),
  getWorkspaceSummary: (...args: unknown[]) => mocks.getWorkspaceSummary(...args),
  readActiveDocument: (...args: unknown[]) => mocks.readActiveDocument(...args),
  readProjectDocument: (...args: unknown[]) => mocks.readProjectDocument(...args),
  saveWorkspaceOpenTabs: (...args: unknown[]) => mocks.saveWorkspaceOpenTabs(...args),
}));

vi.mock('./features/editor/edit-manuscript-text.api', () => ({
  saveManuscriptText: (...args: unknown[]) => mocks.saveManuscriptText(...args),
  recoverEditorDraft: (...args: unknown[]) => mocks.recoverEditorDraft(...args),
}));

vi.mock('./features/world/edit-world-entries.api', () => ({
  readWorldTab: (...args: unknown[]) => mocks.readWorldEntry(...args),
  saveWorldNotes: (...args: unknown[]) => mocks.updateWorldEntry(...args),
  readWorldEntry: (...args: unknown[]) => mocks.readWorldEntry(...args),
  updateWorldEntry: (...args: unknown[]) => mocks.updateWorldEntry(...args),
}));

// Keep the real startup warning state while controlling save timing in these integration cases.
vi.mock('./features/settings/settings-management.store', async (importOriginal) => ({
  ...(await importOriginal<typeof import('./features/settings/settings-management.store')>()),
  useAcknowledgedAutosave: () => mocks.autosaveMode(),
}));

vi.mock('./features/ai/assistant-chat.api', () => ({
  askAssistantChat: (...args: unknown[]) => mocks.askAssistantChat(...args),
}));

vi.mock('./features/ai/model-capability-detection.api', () => ({
  detectModelCapabilities: (...args: unknown[]) => mocks.detectModelCapabilities(...args),
}));

vi.mock('./features/ai/model-connection-profiles.api', () => ({
  deleteModelProfile: (...args: unknown[]) => mocks.deleteModelProfile(...args),
  listModelProfiles: (...args: unknown[]) => mocks.listModelProfiles(...args),
  saveModelProfile: (...args: unknown[]) => mocks.saveModelProfile(...args),
  setActiveModelProfile: (...args: unknown[]) => mocks.setActiveModelProfile(...args),
}));

/** Drive the same session registry used by planning and editorial without loading a full editor. */
function PrivateFormProbe() {
  const [text, setText] = usePrivateDraft<string>('test', 'Editorial task');
  const session = useDraftSession();
  return <>
    <input aria-label="Private task" value={text ?? ''} onChange={(e) => setText(e.target.value || null)} />
    <button onClick={() => session.beginWrite()}>Start private save</button>
  </>;
}

vi.mock('./app/StoryWriterUI', () => ({
  StoryWriterWorkspace: (props: {
    modelProfiles: Array<{ id: string; compatibility_status: string }>;
    modelProfileError: string | null;
    onTestModelProfile: (id: string) => Promise<void>;
    documentContent: string;
    dirtyDocumentCount: number;
    onDocumentTitleChange: (title: string) => void;
    onSaveDocument: () => Promise<boolean>;
    onSaveAllDocuments: () => Promise<boolean>;
    documentTitle: string;
    openDocumentTabs: Array<{ id: string }>;
    onCloseProject: () => void;
    onOpenProject: () => void;
    onOpenRecentProject: (path: string) => void;
    onCloseDocumentTab: (id: string) => void;
    onDocumentChange: (content: string) => void;
    recoveryStatus?: import('react').ReactNode;
    onEditorHistoryDepthChange: (depth: { undoDepth: number; redoDepth: number }) => void;
    onOpenDocument: (storyId: string, documentId: string) => void;
    onOpenWorldEntryDocument: (id: string) => void;
    onAskAssistant: (input: {
      storyId: string;
      documentId: string;
      question: string;
      conversationTurns?: Array<{ role: string; text: string }>;
      contextDocuments?: Array<{ storyId: string; documentId: string; source: string }>;
    }) => Promise<unknown>;
    onQuit: () => void;
  }) => (
    <section>
      <h1>Workspace</h1>
      {props.modelProfiles.map((profile) => (
        <button key={profile.id} type="button" onClick={() => void props.onTestModelProfile(profile.id)}>
          Check {profile.id} · {profile.compatibility_status}
        </button>
      ))}
      {props.modelProfileError && <p>{props.modelProfileError}</p>}
      <PrivateFormProbe />
      {props.recoveryStatus}
      <button
        type="button"
        onClick={() => props.onEditorHistoryDepthChange({ undoDepth: 0, redoDepth: 0 })}
      >
        New history
      </button>
      <p>Draft: {props.documentContent}</p>
      <p>Dirty tabs: {props.dirtyDocumentCount}</p>
      <button type="button" onClick={() => props.onDocumentTitleChange('Newer title')}>
        Rename draft
      </button>
      <button type="button" onClick={() => void props.onSaveDocument()}>
        Save draft
      </button>
      <button
        type="button"
        onClick={() => void props.onSaveAllDocuments().then(mocks.saveAllResult)}
      >
        Save every draft
      </button>
      <p>Active: {props.documentTitle}</p>
      <p>Open tabs: {props.openDocumentTabs.map((tab) => tab.id).join(', ')}</p>
      <button
        type="button"
        onClick={() => props.onDocumentChange(`${props.documentContent} changed`)}
      >
        Dirty current
      </button>
      <button type="button" onClick={() => props.onDocumentChange('')}>
        Clear current
      </button>
      <button
        type="button"
        onClick={() => {
          props.onDocumentChange('Chapter one');
          props.onEditorHistoryDepthChange({ undoDepth: 2, redoDepth: 0 });
        }}
      >
        Retype saved text
      </button>
      <button
        type="button"
        onClick={() => {
          props.onDocumentChange('Chapter one');
          props.onEditorHistoryDepthChange({ undoDepth: 0, redoDepth: 1 });
        }}
      >
        Undo current to save point
      </button>
      <button type="button" onClick={() => props.onOpenDocument('story-main', 'chapter-1')}>
        Open Chapter 1
      </button>
      <button type="button" onClick={() => props.onOpenDocument('story-main', 'chapter-2')}>
        Open Chapter 2
      </button>
      <button type="button" onClick={() => props.onOpenWorldEntryDocument('port')}>Open Port</button>
      <button type="button" onClick={() => props.onOpenWorldEntryDocument('sea')}>Open Sea</button>
      <button
        type="button"
        onClick={() => {
          void props
            .onAskAssistant({
              storyId: 'story-main',
              documentId: 'chapter-1',
              question: 'Test assistant error',
            })
            .catch(() => undefined);
        }}
      >
        Ask assistant
      </button>
      <button
        type="button"
        onClick={() => {
          void props.onAskAssistant({
            storyId: 'story-main',
            documentId: 'chapter-1',
            question: 'Use the requested context',
            contextDocuments: [
              {
                storyId: 'story-main',
                documentId: 'chapter-2',
                source: 'requested',
              },
            ],
          });
        }}
      >
        Ask assistant with requested context
      </button>
      <button type="button" onClick={props.onCloseProject}>
        Close project
      </button>
      <button type="button" onClick={() => props.onOpenRecentProject('/tmp/other')}>
        Open recent
      </button>
      <button type="button" onClick={() => props.onOpenRecentProject('/tmp/project')}>
        Reopen
      </button>
      <button type="button" onClick={props.onOpenProject}>
        Open folder
      </button>
      <button type="button" onClick={() => props.onOpenDocument('story-main', 'chapter-3')}>
        Open Chapter 3
      </button>
      <button type="button" onClick={() => props.onCloseDocumentTab('story-main:chapter-1')}>
        Close Chapter 1
      </button>
      <button type="button" onClick={props.onQuit}>
        Quit
      </button>
    </section>
  ),
}));

/**
 * Stores the workspace value used by the App workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Dirty Close',
  root_path: '/tmp/project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Dirty Close',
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
      word_count: 2,
      scene_count: 0,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
    {
      id: 'chapter-2',
      story_id: 'story-main',
      title: 'Chapter 2',
      kind: 'chapter',
      status: 'draft',
      content_path: '',
      metadata_path: '',
      display_order: 1,
      word_count: 2,
      scene_count: 0,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
};

/**
 * Stores the chapter One value used by the App workflow.
 */
const chapterOne = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: 'Chapter one',
  word_count: 2,
  scene_count: 0,
  last_saved_at: null,
};

/**
 * Stores the chapter Two value used by the App workflow.
 */
const chapterTwo = {
  story_id: 'story-main',
  document_id: 'chapter-2',
  title: 'Chapter 2',
  content: 'Chapter two',
  word_count: 2,
  scene_count: 0,
  last_saved_at: null,
};

beforeEach(() => {
  vi.clearAllMocks();
  mocks.autosaveMode.mockReturnValue('manual');
  mocks.beginBatch.mockResolvedValue({
    operation: 'interrupted',
    record: mocks.recordRow,
    finish: mocks.finishBatch,
  });
  mocks.listBatches.mockResolvedValue({ records: [], damaged: 0 });
  mocks.compareBatch.mockResolvedValue([]);
  mocks.recordRow.mockResolvedValue(undefined);
  mocks.finishBatch.mockResolvedValue(undefined);
  Object.defineProperty(window, '__TAURI_INTERNALS__', {
    configurable: true,
    value: { metadata: { currentWindow: { label: 'main' } } },
  });
  useAppStore.setState({ project: null });
  useStartFromHomeStore.setState({ recentProjects: [], loading: false, error: null });
  mocks.destroyWindow.mockResolvedValue(undefined);
  mocks.onCloseRequested.mockResolvedValue(vi.fn());
  mocks.chooseFolder.mockResolvedValue('/tmp/other');
  mocks.listRecentProjects.mockResolvedValue([]);
  mocks.removeRecentProject.mockResolvedValue([]);
  mocks.listModelProfiles.mockResolvedValue({
    profiles: [],
    active_profile_id: null,
    active_profile: null,
    test_result: null,
  });
  mocks.openExistingProject.mockResolvedValue({
    id: 'project-1',
    name: 'Dirty Close',
    path: '/tmp/project',
    metadata: {},
  });
  mocks.getWorkspaceSummary.mockResolvedValue(workspace);
  mocks.readActiveDocument.mockResolvedValue(chapterOne);
  mocks.readProjectDocument.mockImplementation((_path, _storyId, documentId) =>
    Promise.resolve(documentId === 'chapter-2' ? chapterTwo : chapterOne),
  );
  mocks.saveWorkspaceOpenTabs.mockImplementation((_path, tabs, activeTabId) =>
    Promise.resolve({
      ...workspace,
      open_tabs: tabs.map((tab: { storyId: string; documentId: string }) => ({
        id: `${tab.storyId}:${tab.documentId}`,
        story_id: tab.storyId,
        document_id: tab.documentId,
      })),
      active_tab_id: activeTabId,
      tabs_initialized: true,
    }),
  );
  mocks.focusProjectDocument.mockResolvedValue(chapterTwo);
  mocks.saveManuscriptText.mockImplementation((_path, input) =>
    Promise.resolve({
      activeDocument: {
        story_id: input.storyId,
        document_id: input.documentId,
        title: input.title,
        content: input.content,
        word_count: input.content.trim().split(/\s+/).filter(Boolean).length,
        scene_count: 0,
        last_saved_at: '2026-05-15T00:00:00Z',
      },
    }),
  );
  mocks.askAssistantChat.mockResolvedValue({});
  mocks.recoverEditorDraft.mockResolvedValue(null);
  mocks.confirmRecovery.mockResolvedValue(false);
});

/** Settings returns the updated list with a completed failure. Both views must lose the old pass. */
it('replaces passed profile evidence when the Settings connection check fails', async () => {
  const profile = { id: 'local', compatibility_status: 'passed' };
  mocks.listModelProfiles.mockResolvedValue({ profiles: [profile], active_profile_id: profile.id });
  mocks.detectModelCapabilities.mockResolvedValueOnce({
    active_profile_id: profile.id,
    profiles: [{ ...profile, compatibility_status: 'failed' }],
    capability_result: {
      model_profile_id: profile.id,
      status: 'failed',
      tested_at: '2027-01-01T00:00:00Z',
      warnings: ['Connection test failed. Check the service.'],
    },
  });
  render(<App />);
  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Check local · passed' }));
  expect(await screen.findByRole('button', { name: 'Check local · failed' })).toBeInTheDocument();
  expect(screen.getByText('Connection test failed. Check the service.')).toBeInTheDocument();
  expect(mocks.detectModelCapabilities).toHaveBeenCalledWith(profile.id);
});

/**
 * Covers the behavior where the app keeps assistant chat failures out of the global feedback center.
 */
it('keeps assistant chat failures out of the global feedback center', async () => {
  mocks.askAssistantChat.mockRejectedValueOnce(
    new Error('Assistant response was not valid structured JSON'),
  );

  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByRole('button', { name: 'Ask assistant' }));

  await waitFor(() => expect(mocks.askAssistantChat).toHaveBeenCalledTimes(1));
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app passes an open unsaved requested context document snapshot to the assistant.
 */
it('passes an open unsaved requested context document snapshot to the assistant', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByRole('button', { name: 'Open Chapter 2' }));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));
  fireEvent.click(screen.getByRole('button', { name: 'Ask assistant with requested context' }));

  await waitFor(() => expect(mocks.askAssistantChat).toHaveBeenCalledTimes(1));
  expect(mocks.askAssistantChat).toHaveBeenCalledWith(
    '/tmp/project',
    expect.objectContaining({
      contextDocuments: [
        {
          storyId: 'story-main',
          documentId: 'chapter-2',
          source: 'requested',
        },
      ],
      loadedContextDocuments: [
        expect.objectContaining({
          storyId: 'story-main',
          documentId: 'chapter-2',
          content: 'Chapter two changed',
        }),
      ],
    }),
  );
});

/**
 * Covers the behavior where the app passes open unsaved document snapshots as an internal assistant cache.
 */
it('passes open unsaved document snapshots as an internal assistant cache', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByRole('button', { name: 'Open Chapter 2' }));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));
  fireEvent.click(screen.getByRole('button', { name: 'Ask assistant' }));

  await waitFor(() => expect(mocks.askAssistantChat).toHaveBeenCalledTimes(1));
  expect(mocks.askAssistantChat).toHaveBeenCalledWith(
    '/tmp/project',
    expect.objectContaining({
      loadedContextDocuments: [
        expect.objectContaining({
          storyId: 'story-main',
          documentId: 'chapter-2',
          content: 'Chapter two changed',
        }),
      ],
    }),
  );
});

/**
 * Covers the behavior where the app passes an open blank requested context document snapshot instead of relying on
 * disk.
 */
it('passes an open blank requested context document snapshot instead of relying on disk', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByRole('button', { name: 'Open Chapter 2' }));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByRole('button', { name: 'Clear current' }));
  fireEvent.click(screen.getByRole('button', { name: 'Ask assistant with requested context' }));

  await waitFor(() => expect(mocks.askAssistantChat).toHaveBeenCalledTimes(1));
  expect(mocks.askAssistantChat).toHaveBeenCalledWith(
    '/tmp/project',
    expect.objectContaining({
      loadedContextDocuments: [
        expect.objectContaining({
          storyId: 'story-main',
          documentId: 'chapter-2',
          content: '',
          wordCount: 0,
        }),
      ],
    }),
  );
});

/**
 * Covers the behavior where the app restores the project document tabs saved in workspace state.
 */
it('restores the project document tabs saved in workspace state', async () => {
  mocks.getWorkspaceSummary.mockResolvedValueOnce({
    ...workspace,
    active_story_id: 'story-main',
    active_document_id: 'chapter-2',
    active_tab_id: 'story-main:chapter-2',
    open_tabs: [
      { id: 'story-main:chapter-1', story_id: 'story-main', document_id: 'chapter-1' },
      { id: 'story-main:chapter-2', story_id: 'story-main', document_id: 'chapter-2' },
    ],
    tabs_initialized: true,
  });

  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));

  expect(await screen.findByText('Active: Chapter 2')).toBeInTheDocument();
  expect(
    await screen.findByText('Open tabs: story-main:chapter-1, story-main:chapter-2'),
  ).toBeInTheDocument();
  expect(mocks.readProjectDocument).toHaveBeenCalledTimes(2);
  expect(mocks.readActiveDocument).not.toHaveBeenCalled();
});

/**
 * Covers the behavior where the app asks about each dirty document before closing a project and cancel keeps the
 * project open.
 */
it('asks about each dirty document before closing a project and cancel keeps the project open', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');

  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));
  fireEvent.click(screen.getByRole('button', { name: 'Open Chapter 2' }));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));

  fireEvent.click(screen.getByRole('button', { name: 'Close project' }));

  expect(screen.getByRole('dialog', { name: 'Close project?' })).toHaveTextContent('Chapter 1');
  expect(screen.getByText('Unsaved document 1 of 2')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Discard and continue' }));
  expect(screen.getByRole('dialog', { name: 'Close project?' })).toHaveTextContent('Chapter 2');
  expect(screen.getByText('Unsaved document 2 of 2')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(screen.getByText('Workspace')).toBeInTheDocument();
});

/**
 * Covers the behavior where the app keeps a document dirty when the user manually retypes the saved text.
 */
it('keeps a document dirty when the user manually retypes the saved text', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');

  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));
  fireEvent.click(screen.getByRole('button', { name: 'Retype saved text' }));
  fireEvent.click(screen.getByRole('button', { name: 'Close project' }));

  expect(screen.getByRole('dialog', { name: 'Close project?' })).toHaveTextContent('Chapter 1');
});

/**
 * Covers the behavior where the app clears dirty state when undo returns the document to the saved history point.
 */
it('clears dirty state when undo returns the document to the saved history point', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');

  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));
  fireEvent.click(screen.getByRole('button', { name: 'Undo current to save point' }));
  fireEvent.click(screen.getByRole('button', { name: 'Close project' }));

  await waitFor(() => expect(screen.queryByText('Workspace')).not.toBeInTheDocument());
  expect(screen.queryByRole('dialog', { name: 'Close project?' })).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app routes quit through the same per-document dirty close flow.
 */
it('routes quit through the same per-document dirty close flow', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));

  fireEvent.click(screen.getByRole('button', { name: 'Quit' }));

  expect(screen.getByRole('dialog', { name: 'Quit StoryWriter?' })).toHaveTextContent('Chapter 1');
  fireEvent.click(screen.getByRole('button', { name: 'Save and quit' }));

  await waitFor(() => expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1));
  await waitFor(() => expect(mocks.destroyWindow).toHaveBeenCalledTimes(1));
});

/**
 * Covers the behavior where the app destroys the window after discarding the last dirty document on quit.
 */
it('destroys the window after discarding the last dirty document on quit', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));

  fireEvent.click(screen.getByRole('button', { name: 'Quit' }));
  fireEvent.click(screen.getByRole('button', { name: 'Discard changes' }));

  await waitFor(() => expect(mocks.saveManuscriptText).not.toHaveBeenCalled());
  await waitFor(() => expect(mocks.destroyWindow).toHaveBeenCalledTimes(1));
});

/**
 * Covers the behavior where the app destroys the window after discarding every dirty document on quit.
 */
it('destroys the window after discarding every dirty document on quit', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');

  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));
  fireEvent.click(screen.getByRole('button', { name: 'Open Chapter 2' }));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));

  fireEvent.click(screen.getByRole('button', { name: 'Quit' }));
  expect(screen.getByRole('dialog', { name: 'Quit StoryWriter?' })).toHaveTextContent('Chapter 1');
  fireEvent.click(screen.getByRole('button', { name: 'Discard and continue' }));

  expect(screen.getByRole('dialog', { name: 'Quit StoryWriter?' })).toHaveTextContent('Chapter 2');
  fireEvent.click(screen.getByRole('button', { name: 'Discard changes' }));

  await waitFor(() => expect(mocks.saveManuscriptText).not.toHaveBeenCalled());
  await waitFor(() => expect(mocks.destroyWindow).toHaveBeenCalledTimes(1));
});

/**
 * Covers the behavior where the app destroys the window after saving every dirty document on quit.
 */
it('destroys the window after saving every dirty document on quit', async () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');

  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));
  fireEvent.click(screen.getByRole('button', { name: 'Open Chapter 2' }));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));

  fireEvent.click(screen.getByRole('button', { name: 'Quit' }));
  expect(screen.getByRole('dialog', { name: 'Quit StoryWriter?' })).toHaveTextContent('Chapter 1');
  fireEvent.click(screen.getByRole('button', { name: 'Save and continue' }));

  await waitFor(() => expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1));
  await waitFor(() =>
    expect(screen.getByRole('dialog', { name: 'Quit StoryWriter?' })).toHaveTextContent(
      'Chapter 2',
    ),
  );
  fireEvent.click(screen.getByRole('button', { name: 'Save and quit' }));

  await waitFor(() => expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(mocks.destroyWindow).toHaveBeenCalledTimes(1));
});

/**
 * Covers the behavior where the app surfaces native quit failures after the dirty close flow completes.
 */
it('surfaces native quit failures after the dirty close flow completes', async () => {
  mocks.destroyWindow.mockRejectedValueOnce(new Error('window destroy denied'));
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Open Project' }));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByRole('button', { name: 'Dirty current' }));

  fireEvent.click(screen.getByRole('button', { name: 'Quit' }));
  fireEvent.click(screen.getByRole('button', { name: 'Discard changes' }));

  await waitFor(() => expect(mocks.destroyWindow).toHaveBeenCalledTimes(1));
  expect(await screen.findByRole('alert')).toHaveTextContent('window destroy denied');
});

/** Leave the transport pending until the editor has received newer input. */
function pendingSave() {
  let finish!: (value: unknown) => void;
  const promise = new Promise<unknown>((resolve) => {
    finish = resolve;
  });
  return { promise, finish };
}

it.each(['Save draft', 'Save every draft'])(
  'preserves newer typing and focus during %s',
  async (button) => {
    const pending = pendingSave();
    mocks.saveManuscriptText.mockReturnValueOnce(pending.promise);
    render(<App />);
    fireEvent.click(screen.getByText('Open Project'));
    await screen.findByText('Workspace');
    fireEvent.click(screen.getByText('Dirty current'));
    fireEvent.click(screen.getByText(button));
    await waitFor(() => expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1));
    fireEvent.click(screen.getByText('Dirty current'));
    fireEvent.click(screen.getByText('Rename draft'));
    fireEvent.click(screen.getByText('Open Chapter 2'));
    await screen.findByText('Active: Chapter 2');
    pending.finish({
      activeDocument: { ...chapterOne, content: 'Chapter one changed', disk_version: 'saved-2' },
    });
    await waitFor(() =>
      expect(mocks.recoverEditorDraft).toHaveBeenCalledWith(
        '/tmp/project',
        'write',
        expect.objectContaining({ content: 'Chapter one changed changed', title: 'Newer title' }),
      ),
    );
    expect(screen.getByText('Active: Chapter 2')).toBeInTheDocument();
    expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
  },
);

it('retains a changed world draft when save on close acknowledges an older generation', async () => {
  const pending = pendingSave();
  const world = {
    entry: { id: 'world-1', name: 'Harbor', aliases: [], category_id: 'places' },
    notes: 'First',
    facts: [],
    workspace,
    disk_version: 'world-1',
    metadata_version: 'name-v1',
    facts_version: 'facts-v1',
  };
  mocks.getWorkspaceSummary.mockResolvedValueOnce({
    ...workspace,
    tabs_initialized: true,
    world_entries: [world.entry],
    open_tabs: [{ kind: 'world_entry', id: 'world-entry:world-1', entry_id: 'world-1' }],
    active_tab_id: 'world-entry:world-1',
  });
  mocks.readWorldEntry.mockResolvedValue(world);
  mocks.updateWorldEntry.mockReturnValueOnce(pending.promise);
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Active: Harbor');
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Close project'));
  fireEvent.click(screen.getByText('Save and close'));
  await waitFor(() => expect(mocks.updateWorldEntry).toHaveBeenCalledTimes(1));
  fireEvent.click(screen.getByText('Dirty current'));
  pending.finish({ ...world, notes: 'First changed', disk_version: 'world-2' });
  await screen.findByText('Draft: First changed changed');
  await waitFor(() =>
    expect(mocks.recoverEditorDraft).toHaveBeenCalledWith(
      '/tmp/project',
      'write',
      expect.objectContaining({ content: 'First changed changed' }),
    ),
  );
  expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
  expect(screen.getByRole('dialog', { name: 'Close project?' })).toBeInTheDocument();
});

it('keeps a failed save visible and records the latest local draft for recovery', async () => {
  mocks.saveManuscriptText.mockRejectedValueOnce(new Error('save_conflict'));
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Save draft'));
  await waitFor(() =>
    expect(mocks.recoverEditorDraft).toHaveBeenCalledWith(
      '/tmp/project',
      'write',
      expect.objectContaining({ content: 'Chapter one changed' }),
    ),
  );
  expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
  expect(screen.getByText('Draft: Chapter one changed')).toBeInTheDocument();
});

// The saved file remains authoritative until a deliberate restore and a separate guarded save.
it.each([true, false])(
  'asks before reopening a recoverable draft (restore %s)',
  async (restore) => {
    mocks.readActiveDocument.mockResolvedValueOnce({
      ...chapterOne,
      disk_version: 'external-version',
    });
    mocks.recoverEditorDraft.mockResolvedValueOnce({
      id: 'story-main:chapter-1',
      title: 'Recovered',
      content: 'Unsaved local text',
      diskVersion: 'older-version',
      revisionSource: 'ai_assisted',
    });
    // The comparison is visible before the explicit choice. No native confirm can hide the draft.
    render(<App />);
    fireEvent.click(screen.getByText('Open Project'));
    // The comparison text mounts before the effect opens the native dialog.
    // Wait until the recovery controls are exposed to assistive technology.
    await screen.findByRole('dialog', { name: 'Recover editor draft' });
    expect(screen.getByText(/disk version changed/)).toBeVisible();
    expect(screen.getByDisplayValue('Unsaved local text')).toBeInTheDocument();
    fireEvent.click(
      screen.getByRole('button', { name: restore ? 'Restore draft' : 'Review later' }),
    );
    await screen.findByText(restore ? 'Draft: Unsaved local text' : 'Draft: Chapter one');
    expect(screen.getByText(restore ? 'Dirty tabs: 1' : 'Dirty tabs: 0')).toBeInTheDocument();
    expect(mocks.saveManuscriptText).not.toHaveBeenCalled();
    if (restore) {
      mocks.saveManuscriptText.mockRejectedValueOnce(new Error('save_conflict'));
      fireEvent.click(screen.getByText('Save draft'));
      await waitFor(() =>
        expect(mocks.saveManuscriptText).toHaveBeenCalledWith(
          '/tmp/project',
          expect.objectContaining({ diskVersion: 'older-version', revisionSource: 'ai_assisted' }),
        ),
      );
      expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
    }
  },
);

/** Use two dirty manuscripts so a cancellation also protects a background tab. */
async function editTwoChapters() {
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Open Chapter 2'));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByText('Dirty current'));
}

/** Neither a native request nor a menu action may bypass a clean manuscript's private draft. */
it('keeps private work on native close cancellation and blocks an in-flight write', async () => {
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  const task = await screen.findByLabelText('Private task');
  fireEvent.change(task, { target: { value: 'Private revision' } });
  await waitFor(() => expect(mocks.onCloseRequested).toHaveBeenCalled());
  const preventDefault = vi.fn();
  const requests = mocks.onCloseRequested.mock.calls;
  act(() => { requests[requests.length - 1][0]({ preventDefault }); });
  expect(preventDefault).toHaveBeenCalledOnce();
  expect(screen.getByRole('dialog', { name: 'Discard unsaved private drafts?' })).toBeVisible();
  fireEvent.click(screen.getByText('Keep editing'));
  expect(task).toHaveValue('Private revision');
  fireEvent.click(screen.getByText('Start private save'));
  fireEvent.click(screen.getByText('Quit'));
  expect(screen.getByRole('dialog', { name: 'A private save is in progress' })).toBeVisible();
  expect(screen.queryByText('Discard drafts')).toBeNull();
  expect(mocks.destroyWindow).not.toHaveBeenCalled();
});

/** Discard is only a decision until every other close step has also succeeded. */
it('keeps private work when the manuscript close is cancelled or a replacement fails', async () => {
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  const task = await screen.findByLabelText('Private task');
  fireEvent.change(task, { target: { value: 'Keep this draft' } });
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Quit'));
  fireEvent.click(screen.getByText('Discard drafts'));
  expect(screen.getByRole('dialog', { name: 'Quit StoryWriter?' }).tagName).toBe('DIALOG');
  fireEvent.click(screen.getByText('Cancel'));
  expect(task).toHaveValue('Keep this draft');
  mocks.openExistingProject.mockRejectedValueOnce(new Error('replacement failed'));
  fireEvent.click(screen.getByText('Open recent'));
  fireEvent.click(await screen.findByText('Discard drafts'));
  fireEvent.click(screen.getByText('Discard changes'));
  await screen.findByText(/replacement failed/);
  expect(task).toHaveValue('Keep this draft');
  expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
  expect(mocks.destroyWindow).not.toHaveBeenCalled();
});

it.each(['Open recent', 'Reopen', 'Open folder'])(
  'keeps both drafts, selection and recovery on cancellation of %s',
  async (action) => {
    await editTwoChapters();
    fireEvent.click(screen.getByText(action));
    await screen.findByText('Unsaved document 1 of 2');
    fireEvent.click(screen.getByText('Discard and continue'));
    fireEvent.click(screen.getByText('Cancel'));
    expect(screen.getByText('Active: Chapter 2')).toBeInTheDocument();
    expect(screen.getByText('Dirty tabs: 2')).toBeInTheDocument();
    expect(mocks.openExistingProject).toHaveBeenCalledTimes(1);
    expect(mocks.recoverEditorDraft.mock.calls.some(([, action]) => action === 'clear')).toBe(
      false,
    );
  },
);

it('stages the replacement before clearing discarded drafts and keeps them on load failure', async () => {
  await editTwoChapters();
  mocks.openExistingProject.mockResolvedValueOnce({ path: '/tmp/other', id: 'other' });
  mocks.getWorkspaceSummary.mockRejectedValueOnce(new Error('cannot read target'));
  fireEvent.click(screen.getByText('Open recent'));
  fireEvent.click(await screen.findByText('Discard and continue'));
  fireEvent.click(screen.getByText('Discard changes'));
  await screen.findByText(/cannot read target/);
  expect(useAppStore.getState().project?.path).toBe('/tmp/project');
  expect(screen.getByText('Draft: Chapter two changed')).toBeInTheDocument();
  expect(screen.getByText('Dirty tabs: 2')).toBeInTheDocument();
  expect(mocks.recoverEditorDraft.mock.calls.some(([, action]) => action === 'clear')).toBe(false);
});

/** Recheck the exact approved generation even when the private form is the only open draft. */
it('invalidates a discarded private form if it changes while the new project loads', async () => {
  const pending = pendingSave();
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  const task = await screen.findByLabelText('Private task');
  fireEvent.change(task, { target: { value: 'First decision' } });
  mocks.openExistingProject.mockResolvedValueOnce({ path: '/tmp/other', id: 'other' });
  mocks.getWorkspaceSummary.mockReturnValueOnce(pending.promise);
  fireEvent.click(screen.getByText('Open recent'));
  fireEvent.click(await screen.findByText('Discard drafts'));
  await waitFor(() => expect(mocks.getWorkspaceSummary).toHaveBeenCalledWith('/tmp/other'));
  fireEvent.change(task, { target: { value: 'Later decision' } });
  await act(async () =>
    pending.finish({ ...workspace, project_id: 'other', root_path: '/tmp/other' }),
  );
  expect(useAppStore.getState().project?.path).toBe('/tmp/project');
  expect(task).toHaveValue('Later decision');
  fireEvent.click(screen.getByText('Reopen'));
  fireEvent.click(await screen.findByText('Discard drafts'));
  await waitFor(() => expect(screen.getByLabelText('Private task')).toHaveValue(''));
});

it('refuses to replace the workspace if the author typed while its replacement loaded', async () => {
  const pending = pendingSave();
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  mocks.openExistingProject.mockResolvedValueOnce({ path: '/tmp/other', id: 'other' });
  mocks.getWorkspaceSummary.mockReturnValueOnce(pending.promise);
  fireEvent.click(screen.getByText('Open recent'));
  await waitFor(() => expect(mocks.getWorkspaceSummary).toHaveBeenCalledWith('/tmp/other'));
  fireEvent.click(screen.getByText('Dirty current'));
  await act(async () =>
    pending.finish({ ...workspace, project_id: 'other', root_path: '/tmp/other' }),
  );
  expect(useAppStore.getState().project?.path).toBe('/tmp/project');
  expect(screen.getByText('Draft: Chapter one changed')).toBeInTheDocument();
  expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
});

it('ignores a chapter response for the previous project, even with identical tab ids', async () => {
  const pending = pendingSave();
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  mocks.focusProjectDocument.mockReturnValueOnce(pending.promise);
  fireEvent.click(screen.getByText('Open Chapter 2'));
  mocks.openExistingProject.mockResolvedValueOnce({ path: '/tmp/other', id: 'other' });
  mocks.getWorkspaceSummary.mockResolvedValueOnce({
    ...workspace,
    project_id: 'other',
    root_path: '/tmp/other',
  });
  mocks.readActiveDocument.mockResolvedValueOnce({ ...chapterOne, content: 'Other project' });
  fireEvent.click(screen.getByText('Open recent'));
  await screen.findByText('Draft: Other project');
  await act(async () => pending.finish(chapterTwo));
  expect(screen.getByText('Draft: Other project')).toBeInTheDocument();
  expect(screen.getByText('Open tabs: story-main:chapter-1')).toBeInTheDocument();
});

it('blocks ordinary saves until the pending discard choices have been cancelled', async () => {
  await editTwoChapters();
  fireEvent.click(screen.getByText('Close project'));
  fireEvent.click(screen.getByText('Discard and continue'));
  const cancel = screen.getByText('Cancel');
  cancel.focus();
  fireEvent.click(screen.getByText('Save draft'));
  fireEvent.click(screen.getByText('Save every draft'));
  await waitFor(() => expect(mocks.saveAllResult).toHaveBeenCalledWith(false));
  expect(mocks.saveManuscriptText).not.toHaveBeenCalled();
  expect(screen.getByText('Dirty tabs: 2')).toBeInTheDocument();
  fireEvent.click(cancel);
  fireEvent.click(screen.getByText('Save every draft'));
  await waitFor(() => expect(mocks.saveAllResult).toHaveBeenLastCalledWith(true));
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(2);
});

it('never substitutes a newer edit after waiting behind an earlier save', async () => {
  const pending = pendingSave();
  mocks.saveManuscriptText.mockReturnValueOnce(pending.promise);
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Save draft'));
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Save every draft'));
  await waitFor(() =>
    expect(mocks.recoverEditorDraft).toHaveBeenCalledWith(
      '/tmp/project',
      'write',
      expect.objectContaining({ content: 'Chapter one changed changed' }),
    ),
  );
  fireEvent.click(screen.getByText('Dirty current'));
  pending.finish({
    activeDocument: { ...chapterOne, content: 'Chapter one changed', disk_version: 'v1' },
  });
  await screen.findByText('Chapter 1 — skipped');
  expect(mocks.saveAllResult).toHaveBeenCalledWith(false);
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1);
  expect(screen.getByText('Draft: Chapter one changed changed changed')).toBeInTheDocument();
  expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
});

it.each(['after-delay', 'focus-change'])(
  'rearms a due %s save for new typing without another keystroke',
  async (mode) => {
    mocks.autosaveMode.mockReturnValue(mode);
    const pending = pendingSave();
    mocks.saveManuscriptText.mockReturnValueOnce(pending.promise);
    mocks.readActiveDocument.mockResolvedValueOnce({ ...chapterOne, disk_version: 'v0' });
    render(<App />);
    fireEvent.click(screen.getByText('Open Project'));
    await screen.findByText('Workspace');
    fireEvent.click(screen.getByText('Dirty current'));
    fireEvent.click(screen.getByText('Save every draft'));
    await waitFor(() => expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1));
    vi.useFakeTimers();
    try {
      fireEvent.click(screen.getByText('Dirty current'));
      fireEvent.blur(window);
      await act(() => vi.advanceTimersByTimeAsync(1200));
      expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1);
      await act(async () => {
        pending.finish({
          activeDocument: { ...chapterOne, disk_version: 'v1', content: 'Chapter one changed' },
        });
      });
      expect(mocks.saveAllResult).toHaveBeenCalledWith(false);
      expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(2);
      expect(mocks.saveManuscriptText).toHaveBeenLastCalledWith(
        '/tmp/project',
        expect.objectContaining({
          content: 'Chapter one changed changed',
          diskVersion: 'v1',
          revisionSource: 'autosave',
        }),
      );
    } finally {
      vi.useRealTimers();
    }
  },
);

it('blocks all writes when the private batch record cannot be created', async () => {
  await editTwoChapters();
  mocks.beginBatch.mockRejectedValueOnce(new Error('no space'));
  fireEvent.click(screen.getByText('Save every draft'));
  await screen.findByText('Chapter 2 — skipped');
  expect(screen.getAllByText(/Could not start the Save All record/)).toHaveLength(2);
  expect(mocks.saveManuscriptText).not.toHaveBeenCalled();
  expect(mocks.saveAllResult).toHaveBeenCalledWith(false);
});

/** Return an unattempted checkpoint whose disk and live draft still match their original guards. */
function offerReviewedRetry(number: number, diskVersion: string) {
  const documentId = 'chapter-' + number;
  const id = 'story-main:' + documentId;
  const title = 'Chapter ' + number;
  const target = {
    id,
    title,
    documentId,
    storyId: 'story-main',
    entryId: null,
    status: 'skipped',
    expectedVersion: diskVersion,
    submission: { text: 'fingerprint', draft: 'fingerprint' },
  };
  mocks.listBatches.mockResolvedValue({
    records: [{ operation: 'interrupted', revision: 1, started: 0, targets: [target] }],
    damaged: 0,
  });
  const row = {
    id,
    disk: { id, title, diskVersion, content: 'before' },
    liveMatches: true,
    diskTextMatches: false,
  };
  mocks.compareBatch.mockResolvedValue([row]);
  return row;
}

it('keeps an unattempted draft out of autosave after a conflict until the author retries', async () => {
  mocks.autosaveMode.mockReturnValue('focus-change');
  mocks.focusProjectDocument.mockResolvedValueOnce({ ...chapterTwo, disk_version: 'second' });
  mocks.saveManuscriptText.mockRejectedValueOnce(new Error('save_conflict'));
  await editTwoChapters();
  offerReviewedRetry(2, 'second');
  fireEvent.click(screen.getByText('Save every draft'));
  await screen.findByText('Chapter 2 — skipped');
  fireEvent.blur(window);
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1);
  fireEvent.click(await screen.findByText('Compare saved drafts'));
  fireEvent.click(await screen.findByText('Retry Chapter 2'));
  await screen.findByText('Chapter 2 — saved');
  expect(mocks.compareBatch).toHaveBeenCalledTimes(2);
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(2);
  expect(screen.getByText('Chapter 1 — conflicted')).toBeInTheDocument();
});

it.each(['external save', 'newer typing'])(
  'stops a reviewed retry when %s races the final comparison',
  async (race) => {
    mocks.focusProjectDocument.mockResolvedValueOnce({ ...chapterTwo, disk_version: 'second' });
    mocks.saveManuscriptText.mockRejectedValueOnce(new Error('save_conflict'));
    await editTwoChapters();
    const row = offerReviewedRetry(2, 'second');
    fireEvent.click(screen.getByText('Save every draft'));
    fireEvent.click(await screen.findByText('Compare saved drafts'));
    const pending = pendingSave();
    mocks.compareBatch.mockReturnValueOnce(pending.promise);
    fireEvent.click(await screen.findByText('Retry Chapter 2'));
    if (race === 'newer typing') fireEvent.click(screen.getByText('Dirty current'));
    await act(async () =>
      pending.finish([
        race === 'external save' ? { ...row, disk: { ...row.disk, diskVersion: 'new' } } : row,
      ]),
    );
    expect(await screen.findByText(/Compare again before retrying/)).toBeInTheDocument();
    expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1);
    expect(screen.getByText('Dirty tabs: 2')).toBeInTheDocument();
  },
);

it('does not label an attempted write as skipped when newer typing races its conflict', async () => {
  await editTwoChapters();
  const pending = pendingSave();
  mocks.saveManuscriptText.mockReturnValueOnce(pending.promise);
  fireEvent.click(screen.getByText('Save every draft'));
  await waitFor(() => expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1));
  fireEvent.click(screen.getByText('Open Chapter 1'));
  fireEvent.click(screen.getByText('Dirty current'));
  pending.finish(Promise.reject(new Error('save_conflict')));
  await screen.findByText('Chapter 1 — conflicted');
  expect(screen.getByText('Chapter 2 — skipped')).toBeInTheDocument();
  expect(screen.getByText('Dirty tabs: 2')).toBeInTheDocument();
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1);
});

it('retains committed versions and shows recording warnings without retrying the save', async () => {
  await editTwoChapters();
  mocks.saveManuscriptText.mockResolvedValueOnce({
    activeDocument: { ...chapterOne, content: 'Chapter one changed', disk_version: 'committed' },
  });
  mocks.recordRow.mockRejectedValueOnce(new Error('record failed'));
  mocks.finishBatch.mockRejectedValueOnce(new Error('finish failed'));
  fireEvent.click(screen.getByText('Save every draft'));
  await screen.findByText('Chapter 2 — saved');
  expect(screen.getByText('Chapter 1 — saved')).toBeInTheDocument();
  expect(mocks.recordRow).toHaveBeenCalledWith(
    expect.objectContaining({ status: 'saved', title: 'Chapter 1' }),
    'committed',
  );
  expect(screen.getByText(/record failed.*finish failed/)).toBeInTheDocument();
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(2);
  expect(mocks.saveAllResult).toHaveBeenCalledWith(false);
});

it('rechecks the final dirty set after awaiting the durable receipt', async () => {
  await editTwoChapters();
  const pending = pendingSave();
  mocks.finishBatch.mockReturnValueOnce(pending.promise);
  fireEvent.click(screen.getByText('Save every draft'));
  await waitFor(() => expect(mocks.finishBatch).toHaveBeenCalledTimes(1));
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Save draft'));
  fireEvent.click(screen.getByText('Close project'));
  pending.finish(undefined);
  await screen.findByText(/Newer changes are still unsaved/);
  expect(mocks.saveAllResult).toHaveBeenCalledWith(false);
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(2);
  expect(screen.queryByRole('dialog', { name: 'Close project?' })).toBeNull();
});

it.each(['already saved', 'newly dirty'])(
  'reconciles a chapter edited during the last write when it was %s',
  async (state) => {
    mocks.getWorkspaceSummary.mockResolvedValueOnce({ ...workspace, resolved_root: '/real/root' });
    await editTwoChapters();
    const pending = pendingSave();
    if (state === 'already saved') {
      mocks.saveManuscriptText.mockResolvedValueOnce({
        activeDocument: { ...chapterOne, content: 'Chapter one changed', disk_version: 'v1' },
      });
    } else {
      fireEvent.click(screen.getByText('Open Chapter 1'));
      fireEvent.click(screen.getByText('Undo current to save point'));
    }
    mocks.saveManuscriptText.mockReturnValueOnce(pending.promise);
    fireEvent.click(screen.getByText('Save every draft'));
    await waitFor(() =>
      expect(mocks.saveManuscriptText).toHaveBeenLastCalledWith(
        '/tmp/project',
        expect.objectContaining({
          documentId: 'chapter-2',
          projectId: 'project-1',
          resolvedRoot: '/real/root',
        }),
      ),
    );
    fireEvent.click(screen.getByText('Open Chapter 1'));
    fireEvent.click(screen.getByText('Dirty current'));
    pending.finish({ activeDocument: { ...chapterTwo, content: 'Chapter two changed' } });
    await screen.findByText('Chapter 2 — saved');
    expect(mocks.saveAllResult).toHaveBeenCalledWith(false);
    expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
    expect(screen.getByText('Review Chapter 1')).toBeInTheDocument();
    expect(screen.getByText(/Newer changes are still unsaved/)).toBeInTheDocument();
  },
);

it('reports failed recovery cleanup separately from the two committed chapters', async () => {
  await editTwoChapters();
  mocks.saveManuscriptText.mockResolvedValueOnce({
    activeDocument: { ...chapterOne, content: 'Chapter one changed', disk_version: 'v1' },
  });
  mocks.recoverEditorDraft.mockImplementation((_path, action, tab) =>
    action === 'clear' && tab.documentId === 'chapter-1'
      ? Promise.reject(new Error('cleanup denied'))
      : Promise.resolve(null),
  );
  fireEvent.click(screen.getByText('Save every draft'));
  await screen.findByText('Chapter 2 — saved');
  expect(screen.getByText('Chapter 1 — saved')).toBeInTheDocument();
  expect(screen.getByText(/could not clear the private recovery copy/i)).toBeInTheDocument();
  expect(mocks.saveAllResult).toHaveBeenCalledWith(false);
  fireEvent.click(screen.getByText('Review Chapter 1'));
  expect(screen.getByText('Retry recovery update')).toBeInTheDocument();
  expect(screen.getByText('Dirty tabs: 0')).toBeInTheDocument();
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(2);
});

it('checkpoints every dirty tab first and reports the conflict and unattempted tab for retry', async () => {
  await editTwoChapters();
  offerReviewedRetry(3, 'third');
  mocks.focusProjectDocument.mockResolvedValueOnce({
    ...chapterTwo,
    document_id: 'chapter-3',
    disk_version: 'third',
    content: 'Three',
    title: 'Chapter 3',
  });
  fireEvent.click(screen.getByText('Open Chapter 3'));
  await screen.findByText('Active: Chapter 3');
  fireEvent.click(screen.getByText('Dirty current'));
  mocks.saveManuscriptText
    .mockResolvedValueOnce({ activeDocument: { ...chapterOne, content: 'Chapter one changed' } })
    .mockRejectedValueOnce(new Error('save_conflict'));
  fireEvent.click(screen.getByText('Save every draft'));
  await screen.findByText('Chapter 2 — conflicted');
  expect(screen.getByText('Chapter 1 — saved')).toBeInTheDocument();
  expect(screen.getByText('Chapter 3 — skipped')).toBeInTheDocument();
  const firstWrite = mocks.saveManuscriptText.mock.invocationCallOrder[0];
  const protectedIds = mocks.recoverEditorDraft.mock.calls
    .filter(
      ([, action], i) =>
        action === 'write' && mocks.recoverEditorDraft.mock.invocationCallOrder[i] < firstWrite,
    )
    .map(([, , tab]) => tab.documentId);
  expect(new Set(protectedIds)).toEqual(new Set(['chapter-1', 'chapter-2', 'chapter-3']));
  expect(screen.getByText('Dirty tabs: 2')).toBeInTheDocument();
  fireEvent.click(screen.getByText('Review Chapter 2'));
  expect(screen.getByText('Active: Chapter 2')).toBeInTheDocument();
  fireEvent.click(await screen.findByText('Compare saved drafts'));
  fireEvent.click(await screen.findByText('Retry Chapter 3'));
  await screen.findByText('Chapter 3 — saved');
  expect(screen.getByText('Chapter 2 — conflicted')).toBeInTheDocument();
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(3);
  expect(mocks.saveManuscriptText.mock.calls[2][1].documentId).toBe('chapter-3');
  expect(screen.queryByText('Retry unsaved documents')).toBeNull();
  expect(screen.queryByText('Retry Chapter 2')).toBeNull();
});

it('retries unreadable tabs in the saved order without replacing a draft or losing selection', async () => {
  mocks.getWorkspaceSummary.mockResolvedValueOnce({
    ...workspace,
    tabs_initialized: true,
    active_tab_id: 'story-main:chapter-1',
    open_tabs: workspace.documents.map(({ id }) => ({
      id: 'story-main:' + id,
      story_id: 'story-main',
      document_id: id,
    })),
  });
  mocks.readProjectDocument.mockRejectedValueOnce(new Error('locked'));
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByRole('button', { name: /Retry.*story-main:chapter-1/ }));
  await screen.findByText('Open tabs: story-main:chapter-1, story-main:chapter-2');
  expect(screen.getByText('Active: Chapter 1')).toBeInTheDocument();
  expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
  expect(mocks.saveWorkspaceOpenTabs).not.toHaveBeenCalled();
});

it('persists a changed tab projection once and ignores six spaced text edits', async () => {
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  await waitFor(() => expect(mocks.saveWorkspaceOpenTabs).toHaveBeenCalledTimes(1));
  vi.useFakeTimers();
  try {
    for (let i = 0; i < 6; i++) {
      fireEvent.click(screen.getByText('Dirty current'));
      await act(async () => vi.advanceTimersByTimeAsync(220));
    }
    expect(mocks.saveWorkspaceOpenTabs).toHaveBeenCalledTimes(1);
  } finally {
    vi.useRealTimers();
  }
});

it('does not write any project document when one batch checkpoint fails', async () => {
  await editTwoChapters();
  mocks.recoverEditorDraft.mockImplementation((_path, action, tab) =>
    action === 'write' && tab.documentId === 'chapter-2'
      ? Promise.reject(new Error('Recovery storage full'))
      : Promise.resolve(null),
  );
  fireEvent.click(screen.getByText('Save every draft'));
  await screen.findByText('Chapter 2 — failed');
  expect(screen.getByText('Chapter 1 — skipped')).toBeInTheDocument();
  expect(mocks.saveManuscriptText).not.toHaveBeenCalled();
  expect(screen.getByText('Dirty tabs: 2')).toBeInTheDocument();
});

it('preserves newer typing during an asynchronous tab discard', async () => {
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  const pending = pendingSave();
  mocks.recoverEditorDraft.mockImplementation((_path, action) =>
    action === 'clear' ? pending.promise : Promise.resolve(null),
  );
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Close Chapter 1'));
  fireEvent.click(screen.getByText('Discard changes'));
  await waitFor(() =>
    expect(mocks.recoverEditorDraft).toHaveBeenCalledWith(
      '/tmp/project',
      'clear',
      expect.anything(),
    ),
  );
  fireEvent.click(screen.getByText('Dirty current'));
  await act(async () => pending.finish(null));
  await screen.findByText(/New edits were made/);
  expect(screen.getByText('Draft: Chapter one changed changed')).toBeInTheDocument();
  expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
});

it('keeps the full workspace if a discard cleanup fails, and reprotects cleared tabs', async () => {
  await editTwoChapters();
  mocks.recoverEditorDraft.mockClear();
  mocks.recoverEditorDraft.mockImplementation((_path, action, tab) =>
    action === 'clear' && tab.documentId === 'chapter-2'
      ? Promise.reject(new Error('Locked private file'))
      : Promise.resolve(null),
  );
  fireEvent.click(screen.getByText('Close project'));
  fireEvent.click(screen.getByText('Discard and continue'));
  fireEvent.click(screen.getByText('Discard changes'));
  await screen.findByText(/Could not discard Chapter 2/);
  expect(screen.getByText('Dirty tabs: 2')).toBeInTheDocument();
  expect(mocks.recoverEditorDraft).toHaveBeenLastCalledWith(
    '/tmp/project',
    'write',
    expect.objectContaining({ documentId: 'chapter-1', content: 'Chapter one changed' }),
  );
});

it('leaves an unreadable saved session alone until the tab selection changes', async () => {
  mocks.getWorkspaceSummary.mockResolvedValueOnce({
    ...workspace,
    session_warning: 'Opened without the damaged workspace session.',
  });
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText(/Opened without the damaged/);
  fireEvent.click(screen.getByText('Close project'));
  await screen.findByText('Open Project');
  expect(mocks.saveWorkspaceOpenTabs).not.toHaveBeenCalled();
});

it('keeps the newer project when an earlier open finishes late', async () => {
  const pending = pendingSave();
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  mocks.openExistingProject.mockReturnValueOnce(pending.promise);
  fireEvent.click(screen.getByText('Open recent'));
  await waitFor(() => expect(mocks.openExistingProject).toHaveBeenCalledWith('/tmp/other'));
  mocks.readActiveDocument.mockResolvedValueOnce({ ...chapterOne, content: 'Reopened' });
  fireEvent.click(screen.getByText('Reopen'));
  await screen.findByText('Draft: Reopened');
  await act(async () => pending.finish({ id: 'other', path: '/tmp/other' }));
  expect(screen.getByText('Draft: Reopened')).toBeInTheDocument();
  expect(useAppStore.getState().project?.path).toBe('/tmp/project');
});

it('keeps an unavailable world tab ahead of later chapters after closing an earlier chapter', async () => {
  mocks.getWorkspaceSummary.mockResolvedValueOnce({
    ...workspace,
    tabs_initialized: true,
    active_tab_id: 'story-main:chapter-2',
    open_tabs: [
      { id: 'story-main:chapter-1', story_id: 'story-main', document_id: 'chapter-1' },
      { id: 'world-entry:my-note', kind: 'world_entry', entry_id: 'my-note' },
      { id: 'story-main:chapter-2', story_id: 'story-main', document_id: 'chapter-2' },
    ],
  });
  mocks.readWorldEntry.mockRejectedValueOnce(new Error('temporarily missing'));
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByText('Close Chapter 1'));
  await waitFor(() =>
    expect(mocks.saveWorkspaceOpenTabs).toHaveBeenCalledWith(
      '/tmp/project',
      [
        expect.objectContaining({ kind: 'worldEntry', entryId: 'my-note' }),
        expect.objectContaining({ kind: 'manuscript', documentId: 'chapter-2' }),
      ],
      'story-main:chapter-2',
    ),
  );
});

it('serializes session writes and ignores a delayed selection acknowledgement', async () => {
  const pending = pendingSave();
  mocks.saveWorkspaceOpenTabs.mockReturnValueOnce(pending.promise);
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await waitFor(() => expect(mocks.saveWorkspaceOpenTabs).toHaveBeenCalledTimes(1));
  fireEvent.click(screen.getByText('Open Chapter 2'));
  await screen.findByText('Active: Chapter 2');
  // Force a flush while the first session write still owns the queue.
  fireEvent.click(screen.getByText('Close project'));
  expect(mocks.saveWorkspaceOpenTabs).toHaveBeenCalledTimes(1);
  await act(async () => pending.finish({ ...workspace, active_tab_id: 'story-main:chapter-1' }));
  await screen.findByText('Open Project');
  expect(mocks.saveWorkspaceOpenTabs).toHaveBeenLastCalledWith(
    '/tmp/project',
    expect.any(Array),
    'story-main:chapter-2',
  );
  expect(mocks.saveWorkspaceOpenTabs).toHaveBeenCalledTimes(2);
});

it('allows a failed session save to be retried without another document edit', async () => {
  mocks.saveWorkspaceOpenTabs.mockRejectedValueOnce(new Error('workspace locked'));
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText(/workspace locked/);
  fireEvent.click(screen.getByText('Retry saving tabs'));
  await waitFor(() => expect(mocks.saveWorkspaceOpenTabs).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(screen.queryByText('Retry saving tabs')).not.toBeInTheDocument());
  expect(screen.getByText('Active: Chapter 1')).toBeInTheDocument();
});

it('does not recreate an already discarded draft while another cleanup is pending', async () => {
  await editTwoChapters();
  const pending = pendingSave();
  mocks.recoverEditorDraft.mockClear();
  mocks.recoverEditorDraft.mockImplementation((_path, action, tab) =>
    action === 'clear' && tab.documentId === 'chapter-2' ? pending.promise : Promise.resolve(null),
  );
  fireEvent.click(screen.getByText('Close project'));
  fireEvent.click(screen.getByText('Discard and continue'));
  fireEvent.click(screen.getByText('Discard changes'));
  await waitFor(() =>
    expect(mocks.recoverEditorDraft).toHaveBeenCalledWith(
      '/tmp/project',
      'clear',
      expect.objectContaining({ documentId: 'chapter-2' }),
    ),
  );
  // Cross the normal checkpoint deadline while the first draft is still visible in the old session.
  await act(async () => new Promise<void>((resolve) => window.setTimeout(resolve, 550)));
  const firstActions = mocks.recoverEditorDraft.mock.calls
    .filter(([, , tab]) => tab.documentId === 'chapter-1')
    .map(([, action]) => action);
  await act(async () => pending.finish(null));
  await screen.findByText('Open Project');
  expect(firstActions[firstActions.length - 1]).toBe('clear');
});

/** Replacing the editor from disk also establishes a fresh undo baseline. */
it('keeps a reviewed external reload clean when the previous edit history disappears', async () => {
  mocks.readActiveDocument.mockResolvedValueOnce({ ...chapterOne, disk_version: 'base' });
  const external = {
    ...chapterOne,
    content: 'External rewrite',
    disk_version: 'other',
  };
  mocks.readProjectDocument.mockResolvedValueOnce(external).mockResolvedValueOnce(external);
  mocks.saveManuscriptText.mockRejectedValueOnce(new Error('save_conflict'));
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByText('Retype saved text'));
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Save draft'));
  fireEvent.click(await screen.findByText('Compare with disk'));
  fireEvent.click(await screen.findByText('Discard edits and reload'));
  await screen.findByText('Draft: External rewrite');
  expect(mocks.readProjectDocument).toHaveBeenCalledTimes(2);
  fireEvent.click(screen.getByText('New history'));
  expect(screen.getByText('Dirty tabs: 0')).toBeInTheDocument();
});

/** Enter conflict review from a failed save, with edits to opposite ends of the chapter. */
async function openMergeReview() {
  const original = { ...chapterOne, content: 'First\r\nLast', disk_version: 'base' };
  const external = { ...original, content: 'External\r\nLast', disk_version: 'external' };
  mocks.readActiveDocument.mockResolvedValueOnce(original);
  mocks.readProjectDocument.mockResolvedValueOnce(external);
  mocks.saveManuscriptText.mockRejectedValueOnce(new Error('save_conflict'));
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByText('Dirty current'));
  fireEvent.click(screen.getByText('Save draft'));
  fireEvent.click(await screen.findByText('Compare with disk'));
  // Textareas normalize CRLF for display. The save below must still receive the exact bytes.
  expect(await screen.findByLabelText('Merged preview')).toHaveValue('External\nLast changed');
  return external;
}

/** Adopting a merge changes the next save guard without immediately writing to the project. */
it('keeps the reviewed merge dirty and saves against the verified disk version', async () => {
  const external = await openMergeReview();
  mocks.readProjectDocument.mockResolvedValueOnce(external);
  fireEvent.click(screen.getByText('Open merged draft'));
  await screen.findByText('Draft: External Last changed');
  fireEvent.click(screen.getByText('New history'));
  expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
  await screen.findByText('Draft protected');
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1);
  expect(mocks.recoverEditorDraft).toHaveBeenCalledWith(
    '/tmp/project',
    'write',
    expect.objectContaining({ content: 'External\r\nLast changed', diskVersion: 'external' }),
  );
  fireEvent.click(screen.getByText('Save draft'));
  await screen.findByText('Dirty tabs: 0');
  expect(mocks.saveManuscriptText).toHaveBeenLastCalledWith(
    '/tmp/project',
    expect.objectContaining({ content: 'External\r\nLast changed', diskVersion: 'external' }),
  );
});

/** Reusing a folder with the same starter chapter IDs does not authorize a cross-project merge. */
it('rejects an external replacement of the project during conflict review', async () => {
  await openMergeReview();
  mocks.getWorkspaceSummary.mockResolvedValueOnce({ ...workspace, project_id: 'replacement' });
  fireEvent.click(screen.getByText('Open merged draft'));
  expect(await screen.findByText(/The project changed. Reopen it/)).toBeVisible();
  expect(screen.getByText('Draft: First Last changed')).toBeInTheDocument();
  expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1);
});

/** External writes and changes to the live tab invalidate a preview, including during recheck. */
it.each(['disk', 'draft'])(
  'refuses to adopt an outdated merge after a %s change',
  async (changed) => {
    const external = await openMergeReview();
    const pending = pendingSave();
    mocks.readProjectDocument.mockReturnValueOnce(pending.promise);
    fireEvent.click(screen.getByText('Open merged draft'));
    await waitFor(() => expect(mocks.readProjectDocument).toHaveBeenCalledTimes(2));
    if (changed === 'draft') fireEvent.click(screen.getByText('Dirty current'));
    await act(async () =>
      pending.finish(changed === 'disk' ? { ...external, disk_version: 'newer' } : external),
    );
    expect(await screen.findByText(/The document changed. Close this review/)).toBeVisible();
    expect(
      screen.getByText(
        changed === 'disk' ? 'Draft: First Last changed' : 'Draft: First Last changed changed',
      ),
    ).toBeInTheDocument();
    expect(mocks.saveManuscriptText).toHaveBeenCalledTimes(1);
    expect(screen.getByText('Dirty tabs: 1')).toBeInTheDocument();
  },
);

/** Undoing to the persisted generation must retire a draft, including one whose write is pending. */
it('clears the private snapshot after undo returns to the saved baseline', async () => {
  mocks.readActiveDocument.mockResolvedValueOnce({ ...chapterOne, disk_version: 'base' });
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Workspace');
  fireEvent.click(screen.getByText('Clear current'));
  fireEvent.click(screen.getByText('Protecting draft…'));
  await screen.findByText('Draft protected');
  const record = mocks.recoverEditorDraft.mock.calls.find((call) => call[1] === 'write')?.[2];
  expect(record).toMatchObject({ content: '' });
  fireEvent.click(screen.getByText('Undo current to save point'));
  await waitFor(() =>
    expect(mocks.recoverEditorDraft).toHaveBeenCalledWith(
      '/tmp/project',
      'clear',
      expect.objectContaining({ session: record.session }),
    ),
  );
});

/** The selected chapter must be writable while the remaining drive reads are blocked. */
it('opens the preferred chapter before 79 readers finish and preserves its draft and session', async () => {
  const ids = Array.from({ length: 80 }, (_, i) => 'chapter-' + (i + 1));
  mocks.getWorkspaceSummary.mockResolvedValueOnce({
    ...workspace,
    tabs_initialized: true,
    active_tab_id: 'story-main:chapter-2',
    open_tabs: ids.map((id) => ({
      id: 'story-main:' + id,
      story_id: 'story-main',
      document_id: id,
    })),
  });
  const slow = pendingSave();
  let waiting = 0;
  let peak = 0;
  mocks.readProjectDocument.mockImplementation(async (_path, _story, id) => {
    if (id === 'chapter-2') return chapterTwo;
    peak = Math.max(peak, ++waiting);
    await slow.promise;
    waiting--;
    return { ...chapterOne, document_id: id };
  });
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Active: Chapter 2');
  fireEvent.click(screen.getByText('Dirty current'));
  expect(screen.getByText('Draft: Chapter two changed')).toBeInTheDocument();
  expect(peak).toBe(4);
  await act(async () => {
    await new Promise((resolve) => setTimeout(resolve, 110));
  });
  expect(mocks.saveWorkspaceOpenTabs).not.toHaveBeenCalled();
  await act(async () => slow.finish(null));
  await screen.findByText('Open tabs: ' + ids.map((id) => 'story-main:' + id).join(', '));
  expect(screen.getByText('Draft: Chapter two changed')).toBeInTheDocument();
  expect(peak).toBe(4);
  expect(mocks.readProjectDocument).toHaveBeenCalledTimes(80);
  expect(mocks.saveWorkspaceOpenTabs).not.toHaveBeenCalled();
});

it('drops a background tab response after reopening the same location', async () => {
  const slow = pendingSave();
  mocks.getWorkspaceSummary.mockResolvedValueOnce({
    ...workspace,
    tabs_initialized: true,
    active_tab_id: 'story-main:chapter-1',
    open_tabs: workspace.documents.map(({ id }) => ({
      id: 'story-main:' + id,
      story_id: 'story-main',
      document_id: id,
    })),
  });
  mocks.readProjectDocument.mockResolvedValueOnce(chapterOne).mockReturnValueOnce(slow.promise);
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText('Active: Chapter 1');
  await waitFor(() => expect(mocks.readProjectDocument).toHaveBeenCalledTimes(2));
  fireEvent.click(screen.getByText('Close project'));
  fireEvent.click(await screen.findByText('Open Project'));
  await screen.findByText('Active: Chapter 1');
  await act(async () => slow.finish(chapterTwo));
  expect(screen.getByText('Open tabs: story-main:chapter-1')).toBeInTheDocument();
});

it('refuses a different project between selecting a path and loading its summary', async () => {
  mocks.getWorkspaceSummary.mockResolvedValueOnce({ ...workspace, project_id: 'replacement' });
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  await screen.findByText(/selected project changed while opening/);
  expect(mocks.readActiveDocument).not.toHaveBeenCalled();
  expect(useAppStore.getState().project).toBeNull();
});

/** A newer destination owns focus even if its read completes before an earlier request. */
it('ignores delayed world entry reads after opening a different note and typing', async () => {
  const pending = pendingSave();
  const note = (id: string) => ({
    entry: { id, project_id: workspace.project_id, name: id, aliases: [] },
    notes: 'Weather',
    facts: [],
    disk_version: id,
    workspace,
  });
  mocks.getWorkspaceSummary.mockResolvedValueOnce({ ...workspace, resolved_root: 'original' });
  mocks.readWorldEntry.mockReturnValueOnce(pending.promise).mockResolvedValueOnce(note('sea'));
  render(<App />);
  fireEvent.click(screen.getByText('Open Project'));
  fireEvent.click(await screen.findByText('Open Port'));
  fireEvent.click(screen.getByText('Open Sea'));
  await screen.findByText('Active: sea');
  expect(mocks.readWorldEntry).toHaveBeenCalledWith('/tmp/project', 'sea', undefined, {
    project_id: workspace.project_id,
    resolved_root: 'original',
  });
  fireEvent.click(screen.getByText('Dirty current'));
  await act(async () => pending.finish(note('port')));
  expect(screen.getByText('Active: sea')).toBeInTheDocument();
  expect(screen.getByText('Draft: Weather changed')).toBeInTheDocument();
});
