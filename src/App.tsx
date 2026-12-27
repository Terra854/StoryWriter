/**
 * Connects the root React component to the StoryWriter shell. It keeps the entry point stable
 * while the workspace implementation evolves underneath.
 */
import { useCallback, useEffect, useMemo, useRef, useState, type ComponentType } from 'react';
import { confirm, open } from '@tauri-apps/plugin-dialog';
import { AppShell } from './app/AppShell';
import { StoryWriterWorkspace } from './app/StoryWriterUI';
import { StartFromHomeView } from './features/home/start-from-home';
import { useStartFromHomeStore } from './features/home/start-from-home.store';
import { createProjectFromHome } from './features/home/create-a-project.api';
import { CreateProjectDialog } from './features/home/create-a-project';
import { openExistingProject } from './features/home/open-existing-project.api';
import { createStory } from './features/editor/create-stories.api';
import type { CreateStoryInput } from './features/editor/create-stories.types';
import { deleteDocument } from './features/editor/delete-documents.api';
import { deleteStory } from './features/editor/delete-stories.api';
import { createChapter } from './features/editor/create-chapters.api';
import type { CreateChapterInput } from './features/editor/create-chapters.types';
import { updateStoryMetadata } from './features/editor/edit-story-metadata.api';
import type { EditStoryMetadataInput } from './features/editor/edit-story-metadata.types';
import { renameChapter, reorderChapters } from './features/editor/rename-and-reorder-chapters.api';
import type {
  RenameChapterInput,
  ReorderChaptersInput,
} from './features/editor/rename-and-reorder-chapters.types';
import { recoverEditorDraft, saveManuscriptText } from './features/editor/edit-manuscript-text.api';
import { DirtyDocumentCloseDialog } from './features/editor/multiple-document-tabs';
import { saveWorldCategories } from './features/world/create-world-categories.api';
import type { WorldCategoryDraft } from './features/world/create-world-categories.types';
import { createWorldEntry } from './features/world/create-world-entries.api';
import type { CreateWorldEntryInput } from './features/world/create-world-entries.types';
import { deleteWorldEntry } from './features/world/delete-world-entries.api';
import { updateCalendarConfiguration } from './features/world/calendar-configuration.api';
import {
  createTimelineEvent,
  deleteTimelineEvent,
  updateTimelineEvent,
} from './features/world/timeline-events.api';
import type { CalendarConfiguration } from './features/world/calendar-configuration.types';
import type {
  TimelineEventDraft,
  TimelineEventRecord,
} from './features/world/timeline-events.types';
import {
  acceptWorldEntryEditProposal,
  proposeWorldEntryEdit,
  readWorldEntry,
  rejectWorldEntryEditProposal,
  updateWorldEntry,
} from './features/world/edit-world-entries.api';
import { setContextEntryPin } from './features/context/pin-context-entries.api';
import { readEntityPeekCard } from './features/context/entity-peek-cards.api';
import { askAssistantChat } from './features/ai/assistant-chat.api';
import type {
  AssistantChatInput,
  AssistantLoadedDocumentInput,
} from './features/ai/assistant-chat.types';
import {
  condenseSelection,
  expandSelection,
  rewriteSelection,
} from './features/ai/selection-ai-actions.api';
import type {
  SelectionAiActionInput,
  SelectionAiActionResponse,
} from './features/ai/selection-ai-actions.types';
import {
  createPlannedRevisionFromContinuityIssue,
  runContinuityAudit,
  updateContinuityIssueState,
} from './features/continuity/continuity-audit.api';
import type {
  ContinuityAuditInput,
  ContinuityAuditResponse,
  ContinuityIssue,
} from './features/continuity/continuity-audit.types';
import { detectModelCapabilities } from './features/ai/model-capability-detection.api';
import type { ModelCapabilityDetectionResult } from './features/ai/model-capability-detection.types';
import {
  deleteModelProfile,
  listModelProfiles,
  saveModelProfile,
  setActiveModelProfile,
} from './features/ai/model-connection-profiles.api';
import type {
  ModelProfile,
  ModelProfileDraft,
  ModelProfileTestResult,
  ModelProfilesResult,
} from './features/ai/model-connection-profiles.types';
import type {
  SaveWorldEntryInput,
  WorldEntryDetails,
  WorldEntryDraft,
  WorldEntryEditProposal,
} from './features/world/edit-world-entries.types';
import {
  closeOpenDocumentTabKeepingActive,
  createOpenDocumentTab,
  documentTabId,
  acknowledgeWorldMemory,
  markOpenDocumentTabSaved,
  openDocumentTabPersistenceInput,
  renameOpenDocumentTabPersisted,
  updateOpenDocumentTab,
  upsertOpenDocumentTab,
  worldEntryTabId,
} from './features/editor/multiple-document-tabs.store';
import type {
  OpenDocumentTab,
  OpenDocumentTabInput,
} from './features/editor/multiple-document-tabs.types';
import {
  focusProjectDocument,
  getWorkspaceSummary,
  readActiveDocument,
  readProjectDocument,
  saveWorkspaceOpenTabs,
} from './features/workspace/projectWorkspace.api';
import type {
  ProjectDocumentContent,
  ProjectWorkspace,
} from './features/workspace/projectWorkspace.types';
import { FeedbackCenter } from './shared/components/FeedbackCenter';
import type { ManuscriptHistoryDepth } from './shared/components/ManuscriptEditor';
import { validateStoryEvidence } from './features/search/project-search.api';
import type { EvidenceAnchor } from './features/search/story-memory.types';
import type { SearchLoadedDocument } from './features/search/project-search.types';
import type { WorkspaceEntityLink } from './features/workspace/projectWorkspace.types';
import { useAppStore } from './store';

/**
 * Stores the Workspace View value used by the App workflow.
 */
const WorkspaceView = StoryWriterWorkspace as ComponentType<Record<string, unknown>>;

/**
 * Names the Dirty Close Intent contract so related code can share one typed shape.
 */
type DirtyCloseIntent = 'tab' | 'project' | 'quit';

/**
 * Describes the Dirty Close Flow shape used by the App workflow.
 */
interface DirtyCloseFlow {
  intent: DirtyCloseIntent;
  tabIds: string[];
  index: number;
}

/**
 * Renders or coordinates document Input From Content for the App UI flow.
 */
function documentInputFromContent(document: ProjectDocumentContent): OpenDocumentTabInput {
  return {
    kind: 'manuscript',
    storyId: document.story_id,
    documentId: document.document_id,
    entryId: null,
    title: document.title,
    content: document.content,
    wordCount: document.word_count,
    sceneCount: document.scene_count,
    lastSavedAt: document.last_saved_at,
    diskVersion: document.disk_version,
    entityLinks: document.entity_links,
  };
}

/**
 * Renders or coordinates document Input From World Entry Details for the App UI flow.
 */
function documentInputFromWorldEntryDetails(details: WorldEntryDetails): OpenDocumentTabInput {
  return {
    kind: 'worldEntry',
    storyId: null,
    documentId: null,
    entryId: details.entry.id,
    title: details.entry.name,
    content: details.notes,
    diskVersion: details.disk_version,
    wordCount: countWords(details.notes),
    sceneCount: countScenes(details.notes),
    lastSavedAt: null,
  };
}

/**
 * Renders or coordinates document Content From Tab for the App UI flow.
 */
function documentContentFromTab(tab: OpenDocumentTab): ProjectDocumentContent {
  return {
    story_id: tab.storyId ?? (tab.kind === 'worldEntry' ? 'world-entry' : ''),
    document_id: tab.documentId ?? tab.entryId ?? tab.id,
    title: tab.title,
    content: tab.content,
    word_count: tab.wordCount,
    scene_count: tab.sceneCount,
    disk_version: tab.diskVersion,
    entity_links: tab.entityLinks,
    last_saved_at: tab.lastSavedAt,
  };
}

/**
 * Renders or coordinates assistant Loaded Document From Tab for the App UI flow.
 */
function assistantLoadedDocumentFromTab(tab: OpenDocumentTab): AssistantLoadedDocumentInput | null {
  const document = documentContentFromTab(tab);
  if (!document.story_id || !document.document_id) return null;

  return {
    storyId: document.story_id,
    documentId: document.document_id,
    title: document.title,
    content: document.content,
    wordCount: document.word_count,
    sceneCount: document.scene_count,
  };
}

/**
 * Renders or coordinates assistant Document Key for the App UI flow.
 */
function assistantDocumentKey(
  storyId: string | null | undefined,
  documentId: string | null | undefined,
): string | null {
  if (!storyId || !documentId) return null;
  return `${storyId}\u0000${documentId}`;
}

/**
 * Renders or coordinates assistant Loaded Document Key for the App UI flow.
 */
function assistantLoadedDocumentKey(document: AssistantLoadedDocumentInput): string {
  return `${document.storyId}\u0000${document.documentId}`;
}

/**
 * Renders or coordinates count Words for the App UI flow.
 */
function countWords(content: string): number {
  return content.match(/[\p{L}\p{N}]+(?:['’][\p{L}\p{N}]+)*/gu)?.length ?? 0;
}

/**
 * Renders or coordinates count Scenes for the App UI flow.
 */
function countScenes(content: string): number {
  return content.split('\n').filter((line) => {
    const trimmed = line.trimStart();
    return trimmed.startsWith('# ') || trimmed.startsWith('## ');
  }).length;
}

/**
 * Renders or coordinates App for the App UI flow.
 */
function App() {
  const project = useAppStore((state) => state.project);
  const setProject = useAppStore((state) => state.setProject);
  const recentProjects = useStartFromHomeStore((state) => state.recentProjects);
  const loadRecentProjects = useStartFromHomeStore((state) => state.loadRecentProjects);
  const removeRecentProjectEntry = useStartFromHomeStore((state) => state.removeRecentProjectEntry);
  const [launchError, setLaunchError] = useState<string | null>(null);
  const [createDialogOpen, setCreateDialogOpen] = useState(false);
  const [workspace, setWorkspace] = useState<ProjectWorkspace | null>(null);
  const [activeDocument, setActiveDocument] = useState<ProjectDocumentContent | null>(null);
  const [documentTitle, setDocumentTitle] = useState('');
  const [documentContent, setDocumentContent] = useState('');
  const [documentDirty, setDocumentDirty] = useState(false);
  const [savingDocument, setSavingDocument] = useState(false);
  const [openDocumentTabs, renderOpenTabs] = useState<OpenDocumentTab[]>([]);
  // All draft transitions share this snapshot, including saves that resolve between React renders.
  const latestTabs = useRef<OpenDocumentTab[]>([]);
  const setOpenDocumentTabs = useCallback(
    (change: OpenDocumentTab[] | ((tabs: OpenDocumentTab[]) => OpenDocumentTab[])) => {
      const next = typeof change === 'function' ? change(latestTabs.current) : change;
      latestTabs.current = next;
      renderOpenTabs(next);
    },
    [],
  );
  const savingTargets = useRef(new Map<string, Promise<OpenDocumentTabInput | null>>());
  const checkedRecovery = useRef(new Set<string>());
  const closeDecisions = useRef(new Map<string, number>());
  const [activeDocumentTabId, setActiveDocumentTabId] = useState<string | null>(null);
  const [dirtyCloseFlow, setDirtyCloseFlow] = useState<DirtyCloseFlow | null>(null);
  const [modelProfiles, setModelProfiles] = useState<ModelProfile[]>([]);
  const [activeModelProfileId, setActiveModelProfileId] = useState<string | null>(null);
  const [modelProfileStatus, setModelProfileStatus] = useState<string | null>(null);
  const [modelProfileError, setModelProfileError] = useState<string | null>(null);
  const [modelProfileTestResult, setModelProfileTestResult] =
    useState<ModelProfileTestResult | null>(null);
  const allowNativeWindowCloseRef = useRef(false);
  const requestQuitRef = useRef<() => void>(() => undefined);

  useEffect(() => {
    void loadRecentProjects();
  }, [loadRecentProjects]);

  const applyModelProfilesResult = useCallback((result: ModelProfilesResult, status?: string) => {
    setModelProfiles(result.profiles);
    setActiveModelProfileId(result.active_profile_id ?? null);
    setModelProfileTestResult(result.test_result ?? null);
    if (status) setModelProfileStatus(status);
  }, []);

  const applyModelCapabilitiesResult = useCallback((result: ModelCapabilityDetectionResult) => {
    setModelProfiles(result.profiles);
    setActiveModelProfileId(result.active_profile_id ?? null);
    setModelProfileTestResult({
      profile_id: result.capability_result.model_profile_id,
      status: result.capability_result.status,
      message: `Capabilities recorded: structured ${result.capability_result.structured_output_reliability}; long-form ${result.capability_result.long_form_suitability}.`,
      tested_at: result.capability_result.tested_at,
      model_count: 0,
      warnings: result.capability_result.warnings,
    });
    setModelProfileStatus(null);
  }, []);

  const clearModelProfileFeedback = useCallback(() => {
    setModelProfileStatus(null);
    setModelProfileError(null);
    setModelProfileTestResult(null);
  }, []);

  const loadAppModelProfiles = useCallback(async () => {
    try {
      setModelProfileError(null);
      const result = await listModelProfiles();
      applyModelProfilesResult(result);
    } catch (err: unknown) {
      setModelProfileError(String(err));
    }
  }, [applyModelProfilesResult]);

  const refreshProjectModelProfiles = useCallback(async () => {
    await loadAppModelProfiles();
  }, [loadAppModelProfiles]);

  useEffect(() => {
    const timer = window.setTimeout(() => {
      void loadAppModelProfiles();
    }, 0);
    return () => window.clearTimeout(timer);
  }, [loadAppModelProfiles]);

  const loadProjectWorkspace = useCallback(
    async (path: string) => {
      const loadedWorkspace = await getWorkspaceSummary(path);
      const persistedTabs = loadedWorkspace.tabs_initialized
        ? (loadedWorkspace.open_tabs ?? [])
        : [];
      const restoredTabs =
        persistedTabs.length > 0
          ? (
              await Promise.all(
                persistedTabs.map((tab) =>
                  tab.kind === 'world_entry' && tab.entry_id
                    ? readWorldEntry(path, tab.entry_id)
                        .then((details) =>
                          createOpenDocumentTab(documentInputFromWorldEntryDetails(details)),
                        )
                        .catch(() => null)
                    : tab.story_id && tab.document_id
                      ? readProjectDocument(path, tab.story_id, tab.document_id)
                          .then((document) =>
                            createOpenDocumentTab(documentInputFromContent(document)),
                          )
                          .catch(() => null)
                      : Promise.resolve(null),
                ),
              )
            ).filter((tab): tab is OpenDocumentTab => tab !== null)
          : [];

      if (loadedWorkspace.tabs_initialized && restoredTabs.length === 0) {
        setWorkspace(loadedWorkspace);
        setActiveDocument(null);
        setDocumentTitle('');
        setDocumentContent('');
        setDocumentDirty(false);
        setOpenDocumentTabs([]);
        setActiveDocumentTabId(null);
        return;
      }

      if (restoredTabs.length > 0) {
        const initialTabs = restoredTabs;
        const initialActiveTabId =
          loadedWorkspace.active_tab_id &&
          initialTabs.some((tab) => tab.id === loadedWorkspace.active_tab_id)
            ? loadedWorkspace.active_tab_id
            : (initialTabs[0]?.id ?? null);
        const initialActiveTab = initialTabs.find((tab) => tab.id === initialActiveTabId) ?? null;
        const loadedDocument = initialActiveTab ? documentContentFromTab(initialActiveTab) : null;
        setWorkspace({
          ...loadedWorkspace,
          active_story_id:
            initialActiveTab?.kind === 'manuscript'
              ? (loadedDocument?.story_id ?? loadedWorkspace.active_story_id)
              : null,
          active_document_id:
            initialActiveTab?.kind === 'manuscript'
              ? (loadedDocument?.document_id ?? loadedWorkspace.active_document_id)
              : null,
          active_tab_id: initialActiveTabId,
        });
        setActiveDocument(loadedDocument);
        setDocumentTitle(loadedDocument?.title ?? '');
        setDocumentContent(loadedDocument?.content ?? '');
        setDocumentDirty(false);
        setOpenDocumentTabs(initialTabs);
        setActiveDocumentTabId(initialActiveTabId);
        return;
      }

      const loadedDocument = await readActiveDocument(path);
      setWorkspace(loadedWorkspace);
      setActiveDocument(loadedDocument);
      setDocumentTitle(loadedDocument?.title ?? '');
      setDocumentContent(loadedDocument?.content ?? '');
      setDocumentDirty(false);
      const initialTabs = loadedDocument
        ? [createOpenDocumentTab(documentInputFromContent(loadedDocument))]
        : [];
      setOpenDocumentTabs(initialTabs);
      setActiveDocumentTabId(initialTabs[0]?.id ?? null);
    },
    [setOpenDocumentTabs],
  );

  // Recovery stays separate from the active draft until the author explicitly chooses to restore it.
  useEffect(() => {
    if (!project) {
      checkedRecovery.current.clear();
      return;
    }
    for (const tab of openDocumentTabs) {
      const key = JSON.stringify([project.path, tab.id]);
      if (!tab.diskVersion || checkedRecovery.current.has(key)) continue;
      checkedRecovery.current.add(key);
      void recoverEditorDraft(project.path, 'read', tab)
        .then(async (draft) => {
          if (
            !draft ||
            useAppStore.getState().project !== project ||
            draft.id !== tab.id ||
            (draft.content === tab.content && draft.title === tab.title)
          )
            return;
          const changed = draft.diskVersion !== tab.diskVersion;
          const restore = await confirm(
            (changed ? 'The disk version changed. ' : '') +
              'Restore the unsaved draft for “' +
              tab.title +
              '” in the editor? The saved file will stay unchanged.',
            {
              title: 'Recover editor draft',
              okLabel: 'Restore draft',
              cancelLabel: 'Keep saved version',
            },
          );
          if (!restore || useAppStore.getState().project !== project) return;
          setOpenDocumentTabs((tabs) =>
            tabs.map((current) =>
              current.id === tab.id &&
              !current.dirty &&
              !current.saving &&
              current.generation === tab.generation &&
              current.diskVersion === tab.diskVersion
                ? {
                    ...current,
                    title: draft.title,
                    content: draft.content,
                    revisionSource: draft.revisionSource,
                    revisionSummary: draft.revisionSummary,
                    generation: current.generation + 1,
                    dirty: true,
                    wordCount: countWords(draft.content),
                    sceneCount: countScenes(draft.content),
                    // A recovery based on different bytes must still conflict on save.
                    diskVersion: draft.diskVersion ?? current.diskVersion,
                  }
                : current,
            ),
          );
        })
        .catch((error: unknown) => {
          if (useAppStore.getState().project === project) setLaunchError(String(error));
        });
    }
  }, [openDocumentTabs, project, setOpenDocumentTabs]);

  const activeOpenTab = openDocumentTabs.find((tab) => tab.id === activeDocumentTabId) ?? null;
  const displayedActiveDocument = useMemo(
    () => (activeOpenTab ? documentContentFromTab(activeOpenTab) : activeDocument),
    [activeOpenTab, activeDocument],
  );
  const displayedDocumentTitle = activeOpenTab?.title ?? documentTitle;
  const displayedDocumentContent = activeOpenTab?.content ?? documentContent;
  const displayedDocumentDirty = activeOpenTab?.dirty ?? documentDirty;
  const displayedSavingDocument = activeOpenTab?.saving ?? savingDocument;
  const dirtyDocumentCount = openDocumentTabs.filter((tab) => tab.dirty).length;
  const dirtyCloseCurrentTabId = dirtyCloseFlow?.tabIds[dirtyCloseFlow.index] ?? null;
  const dirtyCloseCurrentTab =
    openDocumentTabs.find((tab) => tab.id === dirtyCloseCurrentTabId) ?? null;
  const persistedOpenDocumentTabs = useMemo(
    () => openDocumentTabs.map(openDocumentTabPersistenceInput),
    [openDocumentTabs],
  );
  const workspaceRootPath = workspace?.root_path ?? null;

  const persistWorkspaceOpenTabs = useCallback(
    async (tabs = persistedOpenDocumentTabs, activeTabId = activeDocumentTabId) => {
      if (!project || !workspaceRootPath || workspaceRootPath !== project.path) return true;
      try {
        const updatedWorkspace = await saveWorkspaceOpenTabs(project.path, tabs, activeTabId);
        setWorkspace((currentWorkspace) =>
          currentWorkspace?.root_path === updatedWorkspace.root_path
            ? {
                ...currentWorkspace,
                active_story_id: updatedWorkspace.active_story_id,
                active_document_id: updatedWorkspace.active_document_id,
                active_tab_id: updatedWorkspace.active_tab_id,
                open_tabs: updatedWorkspace.open_tabs,
                tabs_initialized: updatedWorkspace.tabs_initialized,
              }
            : currentWorkspace,
        );
        return true;
      } catch (err: unknown) {
        setLaunchError(String(err));
        return false;
      }
    },
    [activeDocumentTabId, persistedOpenDocumentTabs, project, workspaceRootPath],
  );

  useEffect(() => {
    const timer = window.setTimeout(() => {
      void persistWorkspaceOpenTabs();
    }, 0);
    return () => window.clearTimeout(timer);
  }, [persistWorkspaceOpenTabs]);

  const focusOpenTab = useCallback((tab: OpenDocumentTab) => {
    setActiveDocumentTabId(tab.id);
    setActiveDocument(documentContentFromTab(tab));
    setWorkspace((currentWorkspace) =>
      currentWorkspace
        ? {
            ...currentWorkspace,
            active_story_id: tab.kind === 'manuscript' ? tab.storyId : null,
            active_document_id: tab.kind === 'manuscript' ? tab.documentId : null,
            active_tab_id: tab.id,
          }
        : currentWorkspace,
    );
    setDocumentTitle(tab.title);
    setDocumentContent(tab.content);
    setDocumentDirty(tab.dirty);
    setSavingDocument(tab.saving);
  }, []);

  const activateLoadedDocument = useCallback(
    (document: ProjectDocumentContent) => {
      const input = documentInputFromContent(document);
      const tab = createOpenDocumentTab(input);
      setActiveDocument(document);
      setDocumentTitle(document.title);
      setDocumentContent(document.content);
      setDocumentDirty(false);
      setSavingDocument(false);
      setOpenDocumentTabs((currentTabs) => upsertOpenDocumentTab(currentTabs, input));
      setActiveDocumentTabId(tab.id);
    },
    [setOpenDocumentTabs],
  );

  const activateLoadedWorldEntry = useCallback(
    (details: WorldEntryDetails) => {
      const input = documentInputFromWorldEntryDetails(details);
      const tab = createOpenDocumentTab(input);
      const document = documentContentFromTab(tab);
      setActiveDocument(document);
      setDocumentTitle(tab.title);
      setDocumentContent(tab.content);
      setDocumentDirty(false);
      setSavingDocument(false);
      setOpenDocumentTabs((currentTabs) => upsertOpenDocumentTab(currentTabs, input));
      setActiveDocumentTabId(tab.id);
      setWorkspace({
        ...details.workspace,
        active_story_id: null,
        active_document_id: null,
        active_tab_id: tab.id,
      });
    },
    [setOpenDocumentTabs],
  );

  const applyWorkspaceAfterDelete = useCallback(
    async (nextWorkspace: ProjectWorkspace, survivingTabs: OpenDocumentTab[]) => {
      if (!project) return;

      let nextTabs = survivingTabs;
      let nextActiveTabId = nextWorkspace.active_tab_id ?? null;
      let nextActiveTab = nextActiveTabId
        ? (nextTabs.find((tab) => tab.id === nextActiveTabId) ?? null)
        : (nextTabs[0] ?? null);

      if (!nextActiveTab && nextActiveTabId) {
        const persistedTab =
          nextWorkspace.open_tabs?.find((tab) => tab.id === nextActiveTabId) ?? null;
        if (persistedTab?.kind === 'world_entry' && persistedTab.entry_id) {
          const details = await readWorldEntry(project.path, persistedTab.entry_id);
          nextActiveTab = createOpenDocumentTab(documentInputFromWorldEntryDetails(details));
        } else if (persistedTab?.story_id && persistedTab.document_id) {
          const document = await readProjectDocument(
            project.path,
            persistedTab.story_id,
            persistedTab.document_id,
          );
          nextActiveTab = createOpenDocumentTab(documentInputFromContent(document));
        }
        if (nextActiveTab) {
          nextTabs = upsertOpenDocumentTab(nextTabs, {
            kind: nextActiveTab.kind,
            storyId: nextActiveTab.storyId,
            documentId: nextActiveTab.documentId,
            entryId: nextActiveTab.entryId,
            title: nextActiveTab.title,
            content: nextActiveTab.content,
            wordCount: nextActiveTab.wordCount,
            sceneCount: nextActiveTab.sceneCount,
            lastSavedAt: nextActiveTab.lastSavedAt,
          });
        }
      }

      if (!nextActiveTab && nextWorkspace.active_story_id && nextWorkspace.active_document_id) {
        const document = await readProjectDocument(
          project.path,
          nextWorkspace.active_story_id,
          nextWorkspace.active_document_id,
        );
        nextActiveTab = createOpenDocumentTab(documentInputFromContent(document));
        nextActiveTabId = nextActiveTab.id;
        nextTabs = upsertOpenDocumentTab(nextTabs, documentInputFromContent(document));
      }

      setWorkspace(nextWorkspace);
      setOpenDocumentTabs(nextTabs);
      setActiveDocumentTabId(nextActiveTab?.id ?? nextActiveTabId);

      if (nextActiveTab) {
        setActiveDocument(documentContentFromTab(nextActiveTab));
        setDocumentTitle(nextActiveTab.title);
        setDocumentContent(nextActiveTab.content);
        setDocumentDirty(nextActiveTab.dirty);
        setSavingDocument(nextActiveTab.saving);
      } else {
        setActiveDocument(null);
        setDocumentTitle('');
        setDocumentContent('');
        setDocumentDirty(false);
        setSavingDocument(false);
      }
    },
    [setOpenDocumentTabs, project],
  );

  const openProjectAtPath = useCallback(
    async (path: string) => {
      try {
        setLaunchError(null);
        const loadedProject = await openExistingProject(path);
        await loadProjectWorkspace(loadedProject.path);
        await loadAppModelProfiles();
        setProject(loadedProject);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
      }
    },
    [loadAppModelProfiles, loadProjectWorkspace, loadRecentProjects, setProject],
  );

  const openProject = useCallback(async () => {
    try {
      setLaunchError(null);
      const selected = await open({ directory: true, multiple: false });
      if (!selected || typeof selected !== 'string') return;

      await openProjectAtPath(selected);
    } catch (err: unknown) {
      setLaunchError(String(err));
    }
  }, [openProjectAtPath]);

  const removeRecentProjectFromHome = useCallback(
    async (rootPath: string) => {
      try {
        setLaunchError(null);
        await removeRecentProjectEntry(rootPath);
      } catch (err: unknown) {
        setLaunchError(String(err));
      }
    },
    [removeRecentProjectEntry],
  );

  const createProject = useCallback(
    async (name: string) => {
      try {
        setLaunchError(null);
        const selected = await open({ directory: true, multiple: false });
        if (!selected || typeof selected !== 'string') return;

        const createdProject = await createProjectFromHome(name.trim(), selected);
        await loadProjectWorkspace(createdProject.path);
        await loadAppModelProfiles();
        setProject(createdProject);
        void loadRecentProjects();
        setCreateDialogOpen(false);
      } catch (err: unknown) {
        setLaunchError(String(err));
      }
    },
    [loadAppModelProfiles, loadProjectWorkspace, loadRecentProjects, setProject],
  );

  const updateDocumentContent = useCallback(
    (
      content: string,
      revisionContext?: { revisionSource?: string | null; revisionSummary?: string | null },
    ) => {
      const revisionPatch = revisionContext
        ? {
            revisionSource: revisionContext.revisionSource ?? null,
            revisionSummary: revisionContext.revisionSummary ?? null,
          }
        : {};
      if (activeDocumentTabId) {
        setOpenDocumentTabs((tabs) =>
          updateOpenDocumentTab(tabs, activeDocumentTabId, {
            content,
            wordCount: countWords(content),
            sceneCount: countScenes(content),
            ...revisionPatch,
          }),
        );
      }
      setDocumentContent(content);
      setDocumentDirty(true);
    },
    [setOpenDocumentTabs, activeDocumentTabId],
  );

  const updateDocumentTitle = useCallback(
    (title: string) => {
      if (activeDocumentTabId) {
        setOpenDocumentTabs((tabs) => updateOpenDocumentTab(tabs, activeDocumentTabId, { title }));
      }
      setDocumentTitle(title);
      if (activeOpenTab) {
        setDocumentDirty(
          activeOpenTab.historyUndoDepth !== activeOpenTab.savedUndoDepth ||
            title !== activeOpenTab.savedTitle,
        );
        return;
      }
      setDocumentDirty(
        documentContent !== (activeDocument?.content ?? '') ||
          title !== (activeDocument?.title ?? ''),
      );
    },
    [
      setOpenDocumentTabs,
      activeDocument?.content,
      activeDocument?.title,
      activeDocumentTabId,
      activeOpenTab,
      documentContent,
    ],
  );

  const updateEditorHistoryDepth = useCallback(
    (depth: ManuscriptHistoryDepth) => {
      if (!activeDocumentTabId) return;

      setOpenDocumentTabs((tabs) =>
        updateOpenDocumentTab(tabs, activeDocumentTabId, {
          historyUndoDepth: depth.undoDepth,
        }),
      );

      const activeTab = openDocumentTabs.find((tab) => tab.id === activeDocumentTabId) ?? null;
      if (!activeTab) return;

      setDocumentDirty(
        activeTab.title !== activeTab.savedTitle || depth.undoDepth !== activeTab.savedUndoDepth,
      );
    },
    [setOpenDocumentTabs, activeDocumentTabId, openDocumentTabs],
  );

  const writeSubmittedTab = useCallback(
    async (tabToSave: OpenDocumentTab, pendingClose: boolean) => {
      if (!project) return null;

      if (!tabToSave.title.trim()) {
        setLaunchError('Document title is required before saving.');
        return null;
      }

      const savingActiveTab = tabToSave.id === activeDocumentTabId;
      try {
        if (savingActiveTab) setSavingDocument(true);
        setOpenDocumentTabs((tabs) =>
          tabs.map((tab) =>
            tab.id === tabToSave.id
              ? { ...tab, saving: true, submittedGeneration: tabToSave.generation, pendingClose }
              : tab,
          ),
        );
        setLaunchError(null);
        let savedInput: OpenDocumentTabInput;

        if (tabToSave.kind === 'worldEntry') {
          const entryId = tabToSave.entryId;
          if (!entryId) throw new Error('World entry id is required before saving.');
          const currentDetails = await readWorldEntry(project.path, entryId);
          const saved = await updateWorldEntry(project.path, {
            entryId,
            categoryId: currentDetails.entry.category_id,
            name: tabToSave.title,
            aliases: currentDetails.entry.aliases ?? [],
            status: currentDetails.entry.status || 'draft',
            summary: currentDetails.entry.summary ?? '',
            notes: tabToSave.content,
            diskVersion: tabToSave.diskVersion,
            revisionSource: tabToSave.revisionSource,
            revisionSummary: tabToSave.revisionSummary,
            facts: currentDetails.facts ?? [],
          });
          if (useAppStore.getState().project !== project) return null;
          savedInput = documentInputFromWorldEntryDetails(saved);
          setWorkspace((current) =>
            current ? { ...current, world_entries: saved.workspace.world_entries } : current,
          );
        } else {
          if (!tabToSave.storyId || !tabToSave.documentId) {
            throw new Error('Document id is required before saving manuscript text.');
          }
          const saved = await saveManuscriptText(project.path, {
            storyId: tabToSave.storyId,
            documentId: tabToSave.documentId,
            title: tabToSave.title,
            content: tabToSave.content,
            diskVersion: tabToSave.diskVersion,
            revisionSource: tabToSave.revisionSource ?? null,
            revisionSummary: tabToSave.revisionSummary ?? null,
          });
          if (useAppStore.getState().project !== project) return null;
          savedInput = documentInputFromContent(saved.activeDocument);
          setWorkspace((currentWorkspace) =>
            currentWorkspace
              ? {
                  ...currentWorkspace,
                  documents: currentWorkspace.documents.map((document) =>
                    document.story_id === saved.activeDocument.story_id &&
                    document.id === saved.activeDocument.document_id
                      ? {
                          ...document,
                          title: saved.activeDocument.title,
                          word_count: saved.activeDocument.word_count,
                          scene_count: saved.activeDocument.scene_count,
                          last_saved_at: saved.activeDocument.last_saved_at,
                        }
                      : document,
                  ),
                }
              : currentWorkspace,
          );
        }
        if (createOpenDocumentTab(savedInput).id !== tabToSave.id)
          throw new Error('Save response belonged to a different document.');
        setOpenDocumentTabs((tabs) => markOpenDocumentTabSaved(tabs, savedInput, tabToSave));
        const current = latestTabs.current.find((tab) => tab.id === tabToSave.id);
        if (current && (current.dirty || current.diskVersion)) {
          try {
            await recoverEditorDraft(project.path, current.dirty ? 'write' : 'clear', current);
          } catch (recoveryError) {
            setLaunchError(
              'The document saved, but its recovery copy could not be updated. ' +
                String(recoveryError),
            );
          }
        }
        return savedInput;
      } catch (err: unknown) {
        if (useAppStore.getState().project !== project) return null;
        setLaunchError(String(err));
        setOpenDocumentTabs((tabs) =>
          tabs.map((tab) =>
            tab.id === tabToSave.id
              ? { ...tab, saving: false, pendingClose: false, submittedGeneration: null }
              : tab,
          ),
        );
        const current = latestTabs.current.find((tab) => tab.id === tabToSave.id);
        if (current?.dirty) {
          try {
            await recoverEditorDraft(project.path, 'write', current);
          } catch (recoveryError) {
            setLaunchError(String(err) + ' Recovery copy failed. ' + String(recoveryError));
          }
        }
        return null;
      } finally {
        if (savingActiveTab && useAppStore.getState().project === project) setSavingDocument(false);
      }
    },
    [activeDocumentTabId, project, setOpenDocumentTabs],
  );

  // Queue only this target. A second save uses the first acknowledgement as its disk precondition.
  const saveOpenDocumentTab = useCallback(
    async (submitted: OpenDocumentTab, pendingClose = false) => {
      if (!project) return null;
      const key = JSON.stringify([project.path, submitted.id]);
      const prior = savingTargets.current.get(key);
      const work = (async () => {
        if (prior && !(await prior)) return null;
        const current = latestTabs.current.find((tab) => tab.id === submitted.id);
        if (!current || useAppStore.getState().project !== project) return null;
        if (!current.dirty) return openDocumentTabPersistenceInput(current);
        // Never enqueue a stale snapshot behind a more recent save for the same document.
        const snapshot =
          prior || current.diskVersion !== submitted.diskVersion ? current : submitted;
        return writeSubmittedTab(snapshot, pendingClose);
      })();
      savingTargets.current.set(key, work);
      try {
        return await work;
      } finally {
        if (savingTargets.current.get(key) === work) savingTargets.current.delete(key);
      }
    },
    [project, writeSubmittedTab],
  );

  const saveActiveDocument = useCallback(async () => {
    if (!activeOpenTab) return false;
    return Boolean(await saveOpenDocumentTab(activeOpenTab));
  }, [activeOpenTab, saveOpenDocumentTab]);

  const saveAllOpenDocuments = useCallback(async () => {
    if (!project) return false;
    const submitted = latestTabs.current.filter((tab) => tab.dirty);
    // The shared save path owns acknowledgement. Reapplying the series would erase late edits.
    for (const tab of submitted) {
      if (!(await saveOpenDocumentTab(tab))) return false;
    }
    return true;
  }, [project, saveOpenDocumentTab]);

  const createProjectStory = useCallback(
    async (input: CreateStoryInput) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const result = await createStory(project.path, input);
        setWorkspace(result.workspace);
        activateLoadedDocument(result.activeDocument);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [activateLoadedDocument, loadRecentProjects, project],
  );

  const updateProjectStoryMetadata = useCallback(
    async (input: EditStoryMetadataInput) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const result = await updateStoryMetadata(project.path, input);
        setWorkspace(result.workspace);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project],
  );

  const deleteProjectStory = useCallback(
    async (storyId: string) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const nextWorkspace = await deleteStory(project.path, storyId);
        const survivingTabs = openDocumentTabs.filter(
          (tab) => tab.kind !== 'manuscript' || tab.storyId !== storyId,
        );
        await applyWorkspaceAfterDelete(nextWorkspace, survivingTabs);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [applyWorkspaceAfterDelete, loadRecentProjects, openDocumentTabs, project],
  );

  const deleteProjectDocument = useCallback(
    async (storyId: string, documentId: string) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const nextWorkspace = await deleteDocument(project.path, storyId, documentId);
        const survivingTabs = openDocumentTabs.filter(
          (tab) =>
            tab.kind !== 'manuscript' || tab.storyId !== storyId || tab.documentId !== documentId,
        );
        await applyWorkspaceAfterDelete(nextWorkspace, survivingTabs);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [applyWorkspaceAfterDelete, loadRecentProjects, openDocumentTabs, project],
  );

  const saveProjectCalendar = useCallback(
    async (calendar: CalendarConfiguration) => {
      if (!project) return null;
      try {
        setLaunchError(null);
        const result = await updateCalendarConfiguration(project.path, calendar);
        setWorkspace(result.workspace);
        return result;
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [project],
  );

  const createProjectTimelineEvent = useCallback(
    async (event: TimelineEventDraft) => {
      if (!project) return null;
      try {
        setLaunchError(null);
        const result = await createTimelineEvent(project.path, event);
        setWorkspace(result.workspace);
        return result;
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [project],
  );

  const updateProjectTimelineEvent = useCallback(
    async (event: TimelineEventRecord) => {
      if (!project) return null;
      try {
        setLaunchError(null);
        const result = await updateTimelineEvent(project.path, event);
        setWorkspace(result.workspace);
        return result;
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [project],
  );

  const deleteProjectTimelineEvent = useCallback(
    async (eventId: string) => {
      if (!project) return null;
      try {
        setLaunchError(null);
        const result = await deleteTimelineEvent(project.path, eventId);
        setWorkspace(result.workspace);
        return result;
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [project],
  );

  const createProjectChapter = useCallback(
    async (input: CreateChapterInput) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const result = await createChapter(project.path, input);
        setWorkspace(result.workspace);
        activateLoadedDocument(result.activeDocument);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [activateLoadedDocument, loadRecentProjects, project],
  );

  const renameProjectChapter = useCallback(
    async (input: RenameChapterInput) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const result = await renameChapter(project.path, input);
        const targetTabId = documentTabId(input.storyId, input.documentId);
        setWorkspace(result.workspace);
        setOpenDocumentTabs((tabs) =>
          renameOpenDocumentTabPersisted(
            tabs,
            targetTabId,
            result.document.title,
            result.activeDocument?.document_id === input.documentId
              ? result.activeDocument.disk_version
              : null,
          ),
        );

        if (activeDocumentTabId === targetTabId) {
          const currentTab = openDocumentTabs.find((tab) => tab.id === targetTabId) ?? null;
          if (currentTab) {
            const nextTab = {
              ...currentTab,
              title: result.document.title,
              savedTitle: result.document.title,
              dirty: currentTab.historyUndoDepth !== currentTab.savedUndoDepth,
            };
            setActiveDocument(documentContentFromTab(nextTab));
            setDocumentTitle(result.document.title);
            setDocumentContent(nextTab.content);
            setDocumentDirty(nextTab.dirty);
          } else if (result.activeDocument) {
            setActiveDocument(result.activeDocument);
            setDocumentTitle(result.activeDocument.title);
            setDocumentContent(result.activeDocument.content);
            setDocumentDirty(false);
          }
        }

        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [setOpenDocumentTabs, activeDocumentTabId, loadRecentProjects, openDocumentTabs, project],
  );

  const reorderProjectChapters = useCallback(
    async (input: ReorderChaptersInput) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const result = await reorderChapters(project.path, input);
        setWorkspace(result.workspace);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project],
  );

  const saveProjectWorldCategories = useCallback(
    async (categories: WorldCategoryDraft[]) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const result = await saveWorldCategories(project.path, categories);
        setWorkspace(result.workspace);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project],
  );

  const createProjectWorldEntry = useCallback(
    async (input: CreateWorldEntryInput) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const result = await createWorldEntry(project.path, input);
        setWorkspace(result.workspace);
        void loadRecentProjects();
        return result.entry;
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project],
  );

  const deleteProjectWorldEntry = useCallback(
    async (entryId: string) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const nextWorkspace = await deleteWorldEntry(project.path, entryId);
        const survivingTabs = openDocumentTabs.filter(
          (tab) => tab.kind !== 'worldEntry' || tab.entryId !== entryId,
        );
        await applyWorkspaceAfterDelete(nextWorkspace, survivingTabs);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [applyWorkspaceAfterDelete, loadRecentProjects, openDocumentTabs, project],
  );

  const readProjectWorldEntry = useCallback(
    async (entryId: string) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        return await readWorldEntry(project.path, entryId);
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [project],
  );

  const readProjectEntityPeekCard = useCallback(
    async (entryId: string, viewYear?: number | null) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        return await readEntityPeekCard(project.path, entryId, viewYear);
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [project],
  );

  const openProjectWorldEntryDocument = useCallback(
    async (entryId: string) => {
      if (!project) return;
      const targetTabId = worldEntryTabId(entryId);
      const existingTab = openDocumentTabs.find((tab) => tab.id === targetTabId);
      if (existingTab) {
        focusOpenTab(existingTab);
        return;
      }

      try {
        setLaunchError(null);
        const details = await readWorldEntry(project.path, entryId);
        activateLoadedWorldEntry(details);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
      }
    },
    [activateLoadedWorldEntry, focusOpenTab, loadRecentProjects, openDocumentTabs, project],
  );

  const saveProjectWorldEntry = useCallback(
    async (input: SaveWorldEntryInput) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        const result = await updateWorldEntry(project.path, input);
        setWorkspace(result.workspace);
        void loadRecentProjects();
        return result;
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project],
  );

  const setProjectContextEntryPin = useCallback(
    async (entryId: string, pinned: boolean) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        const result = await setContextEntryPin(project.path, entryId, pinned);
        setWorkspace(result.workspace);
        void loadRecentProjects();
        return result;
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project],
  );

  const attachSelectedOpenSnapshotsToAssistantInput = useCallback(
    (input: AssistantChatInput): AssistantChatInput => {
      const selected = new Map<string, AssistantLoadedDocumentInput>();
      const activeKey = input.loadedDocument
        ? assistantLoadedDocumentKey(input.loadedDocument)
        : assistantDocumentKey(input.storyId, input.documentId);

      for (const document of input.loadedContextDocuments ?? []) {
        const key = assistantLoadedDocumentKey(document);
        if (key !== activeKey) selected.set(key, document);
      }

      for (const tab of openDocumentTabs) {
        const snapshot = assistantLoadedDocumentFromTab(tab);
        if (!snapshot) continue;

        const key = assistantLoadedDocumentKey(snapshot);
        if (key === activeKey) continue;

        selected.set(key, snapshot);
      }

      return {
        ...input,
        loadedContextDocuments: Array.from(selected.values()),
      };
    },
    [openDocumentTabs],
  );

  const askProjectAssistant = useCallback(
    async (input: AssistantChatInput) => {
      if (!project) return null;

      setLaunchError(null);
      return askAssistantChat(project.path, attachSelectedOpenSnapshotsToAssistantInput(input));
    },
    [attachSelectedOpenSnapshotsToAssistantInput, project],
  );

  const attachSelectedOpenSnapshotsToSelectionInput = useCallback(
    (input: SelectionAiActionInput): SelectionAiActionInput => {
      const selected = new Map<string, AssistantLoadedDocumentInput>();
      const activeKey = assistantLoadedDocumentKey(input.loadedDocument);

      for (const document of input.loadedContextDocuments ?? []) {
        const key = assistantLoadedDocumentKey(document);
        if (key !== activeKey) selected.set(key, document);
      }

      for (const tab of openDocumentTabs) {
        const snapshot = assistantLoadedDocumentFromTab(tab);
        if (!snapshot) continue;

        const key = assistantLoadedDocumentKey(snapshot);
        if (key === activeKey) continue;

        selected.set(key, snapshot);
      }

      return {
        ...input,
        loadedContextDocuments: Array.from(selected.values()),
      };
    },
    [openDocumentTabs],
  );

  const runProjectSelectionEdit = useCallback(
    async (input: SelectionAiActionInput): Promise<SelectionAiActionResponse | null> => {
      if (!project) return null;

      setLaunchError(null);
      const request = attachSelectedOpenSnapshotsToSelectionInput(input);
      if (request.workflow === 'expand') {
        return expandSelection(project.path, request);
      }
      if (request.workflow === 'condense') {
        return condenseSelection(project.path, request);
      }
      return rewriteSelection(project.path, request);
    },
    [attachSelectedOpenSnapshotsToSelectionInput, project],
  );

  const attachSelectedOpenSnapshotsToContinuityInput = useCallback(
    (input: ContinuityAuditInput): ContinuityAuditInput => {
      const selected = new Map<string, AssistantLoadedDocumentInput>();
      const activeKey = assistantLoadedDocumentKey(input.loadedDocument);

      for (const document of input.loadedContextDocuments ?? []) {
        const key = assistantLoadedDocumentKey(document);
        if (key !== activeKey) selected.set(key, document);
      }

      for (const tab of openDocumentTabs) {
        const snapshot = assistantLoadedDocumentFromTab(tab);
        if (!snapshot) continue;

        const key = assistantLoadedDocumentKey(snapshot);
        if (key === activeKey) continue;

        selected.set(key, snapshot);
      }

      return {
        ...input,
        loadedContextDocuments: Array.from(selected.values()),
      };
    },
    [openDocumentTabs],
  );

  const runProjectContinuityAudit = useCallback(
    async (input: ContinuityAuditInput): Promise<ContinuityAuditResponse | null> => {
      if (!project) return null;

      setLaunchError(null);
      return runContinuityAudit(project.path, attachSelectedOpenSnapshotsToContinuityInput(input));
    },
    [attachSelectedOpenSnapshotsToContinuityInput, project],
  );

  /** Open the exact owner only while the originating lookup is still current.
   * Recheck open tabs after disk IO so a newly opened draft always wins.
   */
  const openEvidenceOwner = useCallback(
    async (anchor: EvidenceAnchor, current: () => boolean) => {
      if (!project || !current() || anchor.source.project_id !== workspace?.project_id)
        return false;
      const { kind, story_id: storyId, document_id: id } = anchor.source;
      const manuscript = kind === 'manuscript';
      if (kind === 'timeline_event' || (manuscript && !storyId)) return false;
      const key = manuscript ? documentTabId(storyId!, id) : worldEntryTabId(id);
      const findTab = () => latestTabs.current.find((tab) => tab.id === key);
      let tab = findTab();
      if (!tab) {
        const input = manuscript
          ? documentInputFromContent(await readProjectDocument(project.path, storyId!, id))
          : documentInputFromWorldEntryDetails(await readWorldEntry(project.path, id));
        if (!current() || useAppStore.getState().project !== project) return false;
        tab = findTab();
        if (!tab) {
          tab = createOpenDocumentTab(input);
          if (tab.id !== key) return false;
          // Reading a closed tab and validating the result are separate native requests.
          // Recheck the actual loaded buffer in case an external editor changed it in between.
          const verified = await validateStoryEvidence(
            project.path,
            [anchor],
            [],
            [
              {
                storyId: tab.storyId ?? 'world-entry',
                documentId: id,
                content: tab.content,
                title: tab.title,
                targetType: manuscript ? 'manuscript' : 'world_entry',
              },
            ],
          );
          if (!current() || useAppStore.getState().project !== project) return false;
          if (verified.results[0]?.status !== 'current' || findTab()) {
            throw new Error('The source changed during navigation.');
          }
          setOpenDocumentTabs([...latestTabs.current, tab]);
        }
      }
      focusOpenTab(tab);
      return true;
    },
    [focusOpenTab, project, setOpenDocumentTabs, workspace?.project_id],
  );

  /** A metadata acknowledgement must not discard typing or switch back to a closed tab. */
  const synchronizeEntityLinks = useCallback(
    (
      result: {
        workspace: ProjectWorkspace;
        story_id: string;
        document_id: string;
        links: WorkspaceEntityLink[];
        disk_version: string;
      },
      expectedVersion: string | null,
    ) => {
      if (
        !project ||
        useAppStore.getState().project !== project ||
        project.path !== result.workspace.root_path
      )
        return;
      const id = documentTabId(result.story_id, result.document_id);
      setOpenDocumentTabs((tabs) =>
        tabs.map((tab) =>
          tab.id === id && tab.diskVersion === expectedVersion
            ? { ...tab, entityLinks: result.links, diskVersion: result.disk_version }
            : tab,
        ),
      );
      setWorkspace(
        (previous) =>
          previous && {
            ...previous,
            documents: previous.documents.map((doc) =>
              doc.id === result.document_id && doc.story_id === result.story_id
                ? { ...doc, entity_links: result.links }
                : doc,
            ),
          },
      );
    },
    [project, setOpenDocumentTabs],
  );

  /** Fact decisions and full restores acknowledge only the old version submitted for that tab. */
  const synchronizeWorldEntry = useCallback(
    (saved: WorldEntryDetails, expectedVersion: string | null) => {
      if (
        !project ||
        useAppStore.getState().project !== project ||
        project.path !== saved.workspace.root_path
      )
        return;
      const id = worldEntryTabId(saved.entry.id);
      const tab = latestTabs.current.find((candidate) => candidate.id === id);
      if (tab && tab.diskVersion !== expectedVersion) return;
      setWorkspace(
        (previous) =>
          previous && {
            ...previous,
            world_entries: saved.workspace.world_entries,
          },
      );
      if (!tab) return;
      const input = documentInputFromWorldEntryDetails(saved);
      setOpenDocumentTabs((tabs) =>
        tabs.map((candidate) => acknowledgeWorldMemory(candidate, input, expectedVersion)),
      );
    },
    [project, setOpenDocumentTabs],
  );

  const updateProjectContinuityIssueState = useCallback(
    async (
      documentId: string,
      issue: ContinuityIssue,
      status: 'open' | 'resolved' | 'ignored' | 'planned_revision',
      loadedDocuments: SearchLoadedDocument[] = [],
    ) => {
      if (!project) return null;

      setLaunchError(null);
      if (status === 'planned_revision') {
        return createPlannedRevisionFromContinuityIssue(
          project.path,
          documentId,
          issue,
          issue.suggested_action ?? issue.message,
          loadedDocuments,
        );
      }
      return updateContinuityIssueState(
        project.path,
        documentId,
        issue.id,
        status,
        null,
        issue,
        loadedDocuments,
      );
    },
    [project],
  );

  const saveProjectModelProfile = useCallback(
    async (draft: ModelProfileDraft) => {
      try {
        setModelProfileError(null);
        setModelProfileStatus(null);
        const result = await saveModelProfile(draft, false);
        applyModelProfilesResult(result, 'Profile saved');
      } catch (err: unknown) {
        setModelProfileError(String(err));
        throw err;
      }
    },
    [applyModelProfilesResult],
  );

  const setProjectActiveModelProfile = useCallback(
    async (profileId: string) => {
      try {
        setModelProfileError(null);
        const result = await setActiveModelProfile(profileId);
        applyModelProfilesResult(result, 'Active profile updated');
      } catch (err: unknown) {
        setModelProfileError(String(err));
        throw err;
      }
    },
    [applyModelProfilesResult],
  );

  const deleteProjectModelProfile = useCallback(
    async (profileId: string) => {
      try {
        setModelProfileError(null);
        setModelProfileStatus(null);
        const result = await deleteModelProfile(profileId);
        applyModelProfilesResult(result, 'Profile deleted');
      } catch (err: unknown) {
        setModelProfileError(String(err));
        throw err;
      }
    },
    [applyModelProfilesResult],
  );

  const testProjectModelProfile = useCallback(
    async (profileId: string) => {
      try {
        setModelProfileError(null);
        setModelProfileTestResult(null);
        setModelProfileStatus('Checking model capabilities...');
        const result = await detectModelCapabilities(profileId);
        applyModelCapabilitiesResult(result);
      } catch (err: unknown) {
        setModelProfileStatus(null);
        setModelProfileError(String(err));
        throw err;
      }
    },
    [applyModelCapabilitiesResult],
  );

  const proposeProjectWorldEntryEdit = useCallback(
    async (entryId: string, instruction: string, draft: WorldEntryDraft | null) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        return await proposeWorldEntryEdit(project.path, entryId, instruction, draft);
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [project],
  );

  const acceptProjectWorldEntryProposal = useCallback(
    async (proposal: WorldEntryEditProposal) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        const result = await acceptWorldEntryEditProposal(project.path, proposal);
        setWorkspace(result.workspace);
        void loadRecentProjects();
        return result;
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project],
  );

  const rejectProjectWorldEntryProposal = useCallback(async (proposal: WorldEntryEditProposal) => {
    try {
      setLaunchError(null);
      return await rejectWorldEntryEditProposal(proposal);
    } catch (err: unknown) {
      setLaunchError(String(err));
      throw err;
    }
  }, []);

  const openProjectDocument = useCallback(
    async (storyId: string, documentId: string) => {
      if (!project) return;
      const targetTabId = documentTabId(storyId, documentId);
      const existingTab = openDocumentTabs.find((tab) => tab.id === targetTabId);
      if (existingTab) {
        focusOpenTab(existingTab);
        void focusProjectDocument(project.path, storyId, documentId).catch((err: unknown) =>
          setLaunchError(String(err)),
        );
        return;
      }

      try {
        setLaunchError(null);
        const focusedDocument = await focusProjectDocument(project.path, storyId, documentId);
        setActiveDocument(focusedDocument);
        setWorkspace((currentWorkspace) =>
          currentWorkspace
            ? {
                ...currentWorkspace,
                active_story_id: focusedDocument.story_id,
                active_document_id: focusedDocument.document_id,
                active_tab_id: targetTabId,
              }
            : currentWorkspace,
        );
        activateLoadedDocument(focusedDocument);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
      }
    },
    [activateLoadedDocument, focusOpenTab, loadRecentProjects, openDocumentTabs, project],
  );

  const applyClosedDocumentTab = useCallback(
    (tabId: string, sourceTabs = openDocumentTabs) => {
      const { tabs, nextActiveTabId } = closeOpenDocumentTabKeepingActive(
        sourceTabs,
        tabId,
        activeDocumentTabId,
      );
      setOpenDocumentTabs(tabs);
      setActiveDocumentTabId(nextActiveTabId);
      setDirtyCloseFlow(null);

      const nextTab = tabs.find((candidate) => candidate.id === nextActiveTabId) ?? null;
      if (nextTab) {
        focusOpenTab(nextTab);
      } else {
        setWorkspace((currentWorkspace) =>
          currentWorkspace
            ? {
                ...currentWorkspace,
                active_story_id: null,
                active_document_id: null,
                active_tab_id: null,
              }
            : currentWorkspace,
        );
        setActiveDocument(null);
        setDocumentTitle('');
        setDocumentContent('');
        setDocumentDirty(false);
        setSavingDocument(false);
      }
    },
    [setOpenDocumentTabs, activeDocumentTabId, focusOpenTab, openDocumentTabs],
  );

  const performCloseProject = useCallback(async () => {
    const persisted = await persistWorkspaceOpenTabs();
    if (!persisted) return;
    if (
      latestTabs.current.some(
        (tab) => tab.dirty && closeDecisions.current.get(tab.id) !== tab.generation,
      )
    ) {
      setLaunchError('New edits were made during close. Review them before closing.');
      return;
    }

    setProject(null);
    setWorkspace(null);
    setActiveDocument(null);
    setDocumentTitle('');
    setDocumentContent('');
    setDocumentDirty(false);
    setSavingDocument(false);
    setOpenDocumentTabs([]);
    setActiveDocumentTabId(null);
    setModelProfiles([]);
    setActiveModelProfileId(null);
    setModelProfileStatus(null);
    setModelProfileError(null);
    setModelProfileTestResult(null);
    setDirtyCloseFlow(null);
    setLaunchError(null);
  }, [setOpenDocumentTabs, persistWorkspaceOpenTabs, setProject]);

  const closeApplicationWindow = useCallback(async () => {
    setDirtyCloseFlow(null);
    if (typeof window === 'undefined') return;

    try {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      allowNativeWindowCloseRef.current = true;
      await getCurrentWindow().destroy();
    } catch (err: unknown) {
      allowNativeWindowCloseRef.current = false;
      setLaunchError(String(err));
    }
  }, []);

  const completeDirtyCloseIntent = useCallback(
    (intent: DirtyCloseIntent) => {
      if (intent === 'project') {
        void performCloseProject();
        return;
      }
      if (intent === 'quit') {
        void persistWorkspaceOpenTabs().then((persisted) => {
          if (!persisted) return;
          if (
            latestTabs.current.some(
              (tab) => tab.dirty && closeDecisions.current.get(tab.id) !== tab.generation,
            )
          ) {
            setLaunchError('New edits were made during quit. Review them before quitting.');
            return;
          }
          void closeApplicationWindow();
        });
      }
    },
    [closeApplicationWindow, performCloseProject, persistWorkspaceOpenTabs],
  );

  const beginDirtyCloseFlow = useCallback(
    (intent: DirtyCloseIntent, tabIds: string[]) => {
      closeDecisions.current.clear();
      if (tabIds.length === 0) {
        completeDirtyCloseIntent(intent);
        return;
      }

      const firstTab = openDocumentTabs.find((tab) => tab.id === tabIds[0]);
      if (firstTab) focusOpenTab(firstTab);
      setLaunchError(null);
      setDirtyCloseFlow({ intent, tabIds, index: 0 });
    },
    [completeDirtyCloseIntent, focusOpenTab, openDocumentTabs],
  );

  const requestCloseProject = useCallback(() => {
    beginDirtyCloseFlow(
      'project',
      openDocumentTabs.filter((tab) => tab.dirty).map((tab) => tab.id),
    );
  }, [beginDirtyCloseFlow, openDocumentTabs]);

  const requestQuitApplication = useCallback(() => {
    beginDirtyCloseFlow(
      'quit',
      openDocumentTabs.filter((tab) => tab.dirty).map((tab) => tab.id),
    );
  }, [beginDirtyCloseFlow, openDocumentTabs]);

  const closeDocumentTab = useCallback(
    (tabId: string) => {
      const tab = openDocumentTabs.find((candidate) => candidate.id === tabId);
      if (!tab) return;
      if (tab.dirty) {
        beginDirtyCloseFlow('tab', [tabId]);
        return;
      }

      applyClosedDocumentTab(tabId);
    },
    [applyClosedDocumentTab, beginDirtyCloseFlow, openDocumentTabs],
  );

  const advanceDirtyCloseFlow = useCallback(
    (flow: DirtyCloseFlow) => {
      const nextIndex = flow.index + 1;
      if (nextIndex >= flow.tabIds.length) {
        const changed = latestTabs.current.filter(
          (tab) => tab.dirty && closeDecisions.current.get(tab.id) !== tab.generation,
        );
        if (changed.length) {
          focusOpenTab(changed[0]);
          setDirtyCloseFlow({
            intent: flow.intent,
            tabIds: changed.map((tab) => tab.id),
            index: 0,
          });
          return;
        }
        setDirtyCloseFlow(null);
        completeDirtyCloseIntent(flow.intent);
        return;
      }

      const nextTab = openDocumentTabs.find((tab) => tab.id === flow.tabIds[nextIndex]);
      if (nextTab) focusOpenTab(nextTab);
      setDirtyCloseFlow({ ...flow, index: nextIndex });
    },
    [completeDirtyCloseIntent, focusOpenTab, openDocumentTabs],
  );

  const cancelDirtyCloseFlow = useCallback(() => {
    setDirtyCloseFlow(null);
  }, []);

  const discardDirtyCloseCurrentDocument = useCallback(() => {
    if (
      !dirtyCloseFlow ||
      !dirtyCloseCurrentTabId ||
      !dirtyCloseCurrentTab ||
      dirtyCloseCurrentTab.saving
    )
      return;
    closeDecisions.current.set(dirtyCloseCurrentTabId, dirtyCloseCurrentTab.generation);
    if (project && dirtyCloseCurrentTab.diskVersion) {
      void recoverEditorDraft(project.path, 'clear', dirtyCloseCurrentTab).catch((error: unknown) =>
        setLaunchError(String(error)),
      );
    }
    if (dirtyCloseFlow.intent === 'tab') {
      applyClosedDocumentTab(dirtyCloseCurrentTabId);
      return;
    }

    advanceDirtyCloseFlow(dirtyCloseFlow);
  }, [
    advanceDirtyCloseFlow,
    applyClosedDocumentTab,
    dirtyCloseCurrentTabId,
    dirtyCloseCurrentTab,
    dirtyCloseFlow,
    project,
  ]);

  const saveDirtyCloseCurrentDocument = useCallback(async () => {
    if (!dirtyCloseFlow || !dirtyCloseCurrentTab) return;

    const savedInput = await saveOpenDocumentTab(dirtyCloseCurrentTab, true);
    if (!savedInput) return;
    const acknowledged = latestTabs.current.find((tab) => tab.id === dirtyCloseCurrentTab.id);
    if (!acknowledged || acknowledged.dirty || acknowledged.saving) return;
    closeDecisions.current.set(acknowledged.id, acknowledged.generation);

    if (dirtyCloseFlow.intent === 'tab') {
      applyClosedDocumentTab(dirtyCloseCurrentTab.id, latestTabs.current);
      return;
    }

    advanceDirtyCloseFlow(dirtyCloseFlow);
  }, [
    advanceDirtyCloseFlow,
    applyClosedDocumentTab,
    dirtyCloseCurrentTab,
    dirtyCloseFlow,
    saveOpenDocumentTab,
  ]);

  useEffect(() => {
    requestQuitRef.current = requestQuitApplication;
  }, [requestQuitApplication]);

  useEffect(() => {
    if (typeof window === 'undefined') {
      return undefined;
    }

    const tauriWindow = window as typeof window & { __TAURI_INTERNALS__?: unknown };
    if (!tauriWindow.__TAURI_INTERNALS__) {
      return undefined;
    }

    let unlisten: (() => void) | undefined;
    void import('@tauri-apps/api/window')
      .then(async ({ getCurrentWindow }) => {
        unlisten = await getCurrentWindow().onCloseRequested((event) => {
          if (allowNativeWindowCloseRef.current) return;
          event.preventDefault();
          requestQuitRef.current();
        });
      })
      .catch((err: unknown) => setLaunchError(String(err)));

    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  if (!project) {
    return (
      <AppShell>
        <StartFromHomeView
          recentProjects={recentProjects}
          onOpenProject={openProject}
          onOpenRecentProject={openProjectAtPath}
          onRemoveRecentProject={removeRecentProjectFromHome}
          onNewStory={() => setCreateDialogOpen(true)}
          modelProfiles={modelProfiles}
          activeModelProfileId={activeModelProfileId}
          modelProfileStatus={modelProfileStatus}
          modelProfileError={modelProfileError}
          modelProfileTestResult={modelProfileTestResult}
          onSaveModelProfile={saveProjectModelProfile}
          onSetActiveModelProfile={setProjectActiveModelProfile}
          onDeleteModelProfile={deleteProjectModelProfile}
          onTestModelProfile={testProjectModelProfile}
          onRefreshModelProfiles={refreshProjectModelProfiles}
          onClearModelProfileFeedback={clearModelProfileFeedback}
        />
        <CreateProjectDialog
          open={createDialogOpen}
          onClose={() => setCreateDialogOpen(false)}
          onCreate={createProject}
        />
        <FeedbackCenter error={launchError} />
      </AppShell>
    );
  }

  return (
    <AppShell>
      <WorkspaceView
        project={project}
        workspace={workspace}
        activeDocument={displayedActiveDocument}
        documentTitle={displayedDocumentTitle}
        documentContent={displayedDocumentContent}
        documentDirty={displayedDocumentDirty}
        savingDocument={displayedSavingDocument}
        openDocumentTabs={openDocumentTabs}
        activeDocumentTabId={activeDocumentTabId}
        dirtyDocumentCount={dirtyDocumentCount}
        recentProjects={recentProjects}
        onDocumentTitleChange={updateDocumentTitle}
        onDocumentChange={updateDocumentContent}
        onEditorHistoryDepthChange={updateEditorHistoryDepth}
        onSaveDocument={saveActiveDocument}
        onSaveAllDocuments={saveAllOpenDocuments}
        onCreateStory={createProjectStory}
        onUpdateStoryMetadata={updateProjectStoryMetadata}
        onDeleteStory={deleteProjectStory}
        onCreateChapter={createProjectChapter}
        onRenameChapter={renameProjectChapter}
        onReorderChapters={reorderProjectChapters}
        onDeleteDocument={deleteProjectDocument}
        onSaveProjectCalendar={saveProjectCalendar}
        onCreateTimelineEvent={createProjectTimelineEvent}
        onUpdateTimelineEvent={updateProjectTimelineEvent}
        onDeleteTimelineEvent={deleteProjectTimelineEvent}
        onSaveWorldCategories={saveProjectWorldCategories}
        onCreateWorldEntry={createProjectWorldEntry}
        onDeleteWorldEntry={deleteProjectWorldEntry}
        onReadWorldEntry={readProjectWorldEntry}
        onReadEntityPeekCard={readProjectEntityPeekCard}
        onOpenWorldEntryDocument={openProjectWorldEntryDocument}
        onSaveWorldEntry={saveProjectWorldEntry}
        onSetContextEntryPin={setProjectContextEntryPin}
        onAskAssistant={askProjectAssistant}
        onRunSelectionEdit={runProjectSelectionEdit}
        onRunContinuityAudit={runProjectContinuityAudit}
        onUpdateContinuityIssueState={updateProjectContinuityIssueState}
        modelProfiles={modelProfiles}
        activeModelProfileId={activeModelProfileId}
        modelProfileStatus={modelProfileStatus}
        modelProfileError={modelProfileError}
        modelProfileTestResult={modelProfileTestResult}
        onSaveModelProfile={saveProjectModelProfile}
        onSetActiveModelProfile={setProjectActiveModelProfile}
        onDeleteModelProfile={deleteProjectModelProfile}
        onTestModelProfile={testProjectModelProfile}
        onRefreshModelProfiles={refreshProjectModelProfiles}
        onClearModelProfileFeedback={clearModelProfileFeedback}
        onProposeWorldEntryEdit={proposeProjectWorldEntryEdit}
        onAcceptWorldEntryProposal={acceptProjectWorldEntryProposal}
        onRejectWorldEntryProposal={rejectProjectWorldEntryProposal}
        onOpenDocument={openProjectDocument}
        onOpenEvidenceOwner={openEvidenceOwner}
        onEntityLinksSaved={synchronizeEntityLinks}
        onWorldMemorySaved={synchronizeWorldEntry}
        onCloseDocumentTab={closeDocumentTab}
        onImportExportWorkspaceChange={setWorkspace}
        onOpenProject={openProject}
        onOpenRecentProject={openProjectAtPath}
        onRemoveRecentProject={removeRecentProjectFromHome}
        onCloseProject={requestCloseProject}
        onQuit={requestQuitApplication}
      />
      {dirtyCloseFlow && dirtyCloseCurrentTab && (
        <DirtyDocumentCloseDialog
          title={dirtyCloseCurrentTab.title}
          heading={
            dirtyCloseFlow.intent === 'quit'
              ? 'Quit StoryWriter?'
              : dirtyCloseFlow.intent === 'project'
                ? 'Close project?'
                : 'Close document?'
          }
          progressLabel={
            dirtyCloseFlow.tabIds.length > 1
              ? `Unsaved document ${dirtyCloseFlow.index + 1} of ${dirtyCloseFlow.tabIds.length}`
              : null
          }
          prompt={`Save changes to "${dirtyCloseCurrentTab.title}" before ${dirtyCloseFlow.intent === 'quit' ? 'quitting' : 'closing'}?`}
          saving={dirtyCloseCurrentTab.saving}
          discardLabel={
            dirtyCloseFlow.intent === 'tab' ||
            dirtyCloseFlow.index === dirtyCloseFlow.tabIds.length - 1
              ? 'Discard changes'
              : 'Discard and continue'
          }
          saveLabel={
            dirtyCloseFlow.intent === 'quit'
              ? dirtyCloseFlow.index === dirtyCloseFlow.tabIds.length - 1
                ? 'Save and quit'
                : 'Save and continue'
              : dirtyCloseFlow.index === dirtyCloseFlow.tabIds.length - 1
                ? 'Save and close'
                : 'Save and continue'
          }
          onCancel={cancelDirtyCloseFlow}
          onDiscardAndClose={discardDirtyCloseCurrentDocument}
          onSaveAndClose={saveDirtyCloseCurrentDocument}
        />
      )}
      <FeedbackCenter error={launchError} />
    </AppShell>
  );
}

export default App;
