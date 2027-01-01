/**
 * Connects the root React component to the StoryWriter shell. It keeps the entry point stable
 * while the workspace implementation evolves underneath.
 */
import { StartupNotices } from './app/startup-notices';
import { SaveBatchRecovery } from './features/editor/save-batch-recovery';
import {
  beginSaveBatch,
  canRetryBatchTarget,
  compareSaveBatch,
  type BatchTarget,
  type SaveReceipt,
} from './features/editor/save-batch';
import { readSessionTabs } from './features/editor/session-reads';
import {
  countManuscriptWords as countWords,
  countManuscriptScenes as countScenes,
} from './features/editor/word-and-scene-counts.store';
import {
  useCallback,
  useEffect,
  useEffectEvent,
  useMemo,
  useRef,
  useState,
  type ComponentType,
} from 'react';
import { useAcknowledgedAutosave } from './features/settings/settings-management.store';
import { createAutosaveTimers } from './features/editor/autosave';
import { applyScene, checkSceneTabs, type SceneRequest } from './features/editor/scene-change';
import { useDraftProtection } from './features/editor/use-draft-protection';
import { recoveryAncestor } from './features/editor/conflict-merge';
import type { EditorDraft } from './features/editor/edit-manuscript-text.api';
import { open } from '@tauri-apps/plugin-dialog';
import { AppShell } from './app/AppShell';
import { PendingSaveRescue } from './features/revisions/pending-save-rescue';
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
import { linksForSource } from './features/context/inline-entity-links.store';
import { renameChapter, reorderChapters } from './features/editor/rename-and-reorder-chapters.api';
import type {
  RenameChapterInput,
  ReorderChaptersInput,
} from './features/editor/rename-and-reorder-chapters.types';
import { saveManuscriptText } from './features/editor/edit-manuscript-text.api';
import { DirtyDocumentCloseDialog } from './features/editor/multiple-document-tabs';
import { DraftSession, DraftSessionContext } from './features/workspace/private-drafts';
import { factDraftIdentity, requireFinishedFactDrafts } from './features/world/fact-drafts';
import { PrivateDraftDialog } from './features/workspace/leave-dialog';
import { saveWorldCategories } from './features/world/create-world-categories.api';
import type { WorldCategoryDraft } from './features/world/create-world-categories.types';
import { createWorldEntry } from './features/world/create-world-entries.api';
import type { CreateWorldEntryInput } from './features/world/create-world-entries.types';
import { deleteWorldEntry } from './features/world/delete-world-entries.api';
import { requireLibraryReview, reviewedLibrary, type WorldLibraryGuard } from './features/world/library-guard';
import { updateCalendarConfiguration } from './features/world/calendar-configuration.api';
import {
  createTimelineEvent,
  deleteTimelineEvent,
  listTimelineEvents,
  previewTimelineEventRemoval,
  updateTimelineEvent,
} from './features/world/timeline-events.api';
import type { CalendarConfiguration } from './features/world/calendar-configuration.types';
import type {
  TimelineEventDraft,
  TimelineEventRecord,
  TimelineEventsResult,
  TimelineOwner,
} from './features/world/timeline-events.types';
import {
  acceptWorldEntryEditProposal,
  proposeWorldEntryEdit,
  readWorldEntry,
  readWorldTab,
  saveWorldNotes,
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
  continueFromCursor,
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
import { continuityReviewNote } from './features/continuity/continuity-proof';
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
  applyChapterVersionChanges,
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
  WorkspaceOpenDocumentTab,
} from './features/workspace/projectWorkspace.types';
import { FeedbackCenter } from './shared/components/FeedbackCenter';
import type { ManuscriptHistoryDepth } from './shared/components/ManuscriptEditor';
import { validateStoryEvidence } from './features/search/project-search.api';
import type { EvidenceAnchor } from './features/search/story-memory.types';
import type { SearchLoadedDocument } from './features/search/project-search.types';
import type { WorkspaceEntityLink } from './features/workspace/projectWorkspace.types';
import { useAppStore } from './store';
import {
  deletedSessionTab,
  deletionBlocked,
  deletionWarning,
  survivingTabs,
  type DeleteTarget,
} from './features/editor/deleted-work.store';

/**
 * Stores the Workspace View value used by the App workflow.
 */
const WorkspaceView = StoryWriterWorkspace as ComponentType<Record<string, unknown>>;

/**
 * Names the Dirty Close Intent contract so related code can share one typed shape.
 */
type DirtyCloseIntent = 'tab' | 'project' | 'quit' | { path: string; createName?: string };

/** Retain failed reads in the ordered session without presenting an editable blank document. */
interface UnavailableTab {
  tab: WorkspaceOpenDocumentTab;
  index: number;
  reason: string;
  preferred: boolean;
  loading?: boolean;
}

/** One result per tab at the start of Save All, even after an early failure. */
interface BatchOutcome {
  id: string;
  title: string;
  status: 'saved' | 'failed' | 'conflicted' | 'skipped';
  reason?: string;
}

/** The close prompt and Save All each own an exclusive set of permitted writes. */
type SaveIntent = 'manual' | 'automatic' | 'close' | 'batch';

/** A committed document stays committed even if its private recovery update fails. */
interface SaveResult {
  status: 'saved' | 'skipped' | 'failed';
  committedVersion?: string;
  reason?: string;
}

/** Compare all open tabs with the submitted snapshots after the last asynchronous step. */
function reconcileBatch(results: BatchOutcome[], tabs: OpenDocumentTab[]) {
  const rows = new Map(results.map((row) => [row.id, row]));
  const warning = 'Newer changes are still unsaved.';
  for (const { id, title, dirty } of tabs) {
    if (!dirty) continue;
    const row = rows.get(id);
    if (!row) {
      rows.set(id, { id, title, status: 'skipped', reason: warning });
    } else if (row.status === 'saved' && !row.reason?.includes(warning)) {
      rows.set(id, { ...row, reason: [row.reason, warning].filter(Boolean).join(' ') });
    }
  }
  return [...rows.values()];
}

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
function documentInputFromWorldEntryDetails(
  details: Pick<
    WorldEntryDetails,
    'entry' | 'notes' | 'disk_version' | 'metadata_version' | 'facts_version'
  >,
): OpenDocumentTabInput {
  return {
    kind: 'worldEntry',
    storyId: null,
    documentId: null,
    entryId: details.entry.id,
    title: details.entry.name,
    content: details.notes,
    diskVersion: details.disk_version,
    metadataVersion: details.metadata_version,
    factsVersion: details.facts_version,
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
    reloadEpoch: tab.reloadEpoch,
    entity_links: linksForSource(tab.entityLinks, tab.savedContent),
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

/** Read a qualified tab without touching workspace state until the entire replacement is ready. */
async function readSessionTab(
  path: string,
  tab: WorkspaceOpenDocumentTab,
  scope: Pick<ProjectWorkspace, 'project_id' | 'resolved_root'>,
) {
  let input: OpenDocumentTabInput;
  if (tab.kind === 'world_entry' && tab.entry_id) {
    input = documentInputFromWorldEntryDetails(
      await readWorldTab(path, tab.entry_id, scope.project_id, scope.resolved_root),
    );
  } else if (tab.story_id && tab.document_id) {
    input = documentInputFromContent(
      await readProjectDocument(path, tab.story_id, tab.document_id),
    );
  } else {
    throw new Error('The saved tab is missing its document identity.');
  }
  const loaded = createOpenDocumentTab(input);
  if (loaded.id !== tab.id) throw new Error('The returned document does not match this tab.');
  return loaded;
}

/** Keep failed identities in place while comparing only selection and ordered identities. */
function projectTabSession(
  tabs: OpenDocumentTab[],
  activeTabId: string | null,
  unavailable: UnavailableTab[],
) {
  const identities = tabs.map(({ kind, storyId, documentId, entryId }) => ({
    kind,
    storyId,
    documentId,
    entryId,
  }));
  for (const { index, tab, preferred } of unavailable) {
    if (tabs.some((item) => item.id === tab.id)) continue;
    identities.splice(index, 0, {
      kind: tab.kind === 'world_entry' ? 'worldEntry' : 'manuscript',
      storyId: tab.story_id || null,
      documentId: tab.document_id || null,
      entryId: tab.entry_id || null,
    });
    if (preferred) activeTabId = tab.id;
  }
  return JSON.stringify({ identities, activeTabId });
}

/** Stage only the preferred body. Reserve every other identity in the persisted order. */
async function loadProjectWorkspace(path: string, expectedId: string) {
  const workspace = await getWorkspaceSummary(path);
  if (workspace.project_id !== expectedId) {
    throw new Error('The selected project changed while opening. Choose its folder again.');
  }
  const unavailable: UnavailableTab[] = [];
  let tabs: OpenDocumentTab[];
  if (workspace.tabs_initialized) {
    const saved = workspace.open_tabs ?? [];
    const first = Math.max(
      0,
      saved.findIndex((tab) => tab.id === workspace.active_tab_id),
    );
    tabs = [];
    for (const [index, tab] of saved.entries()) {
      if (index !== first) {
        unavailable.push({ tab, index, reason: '', preferred: false, loading: true });
        continue;
      }
      try {
        tabs.push(await readSessionTab(path, tab, workspace));
      } catch (error) {
        unavailable.push({ tab, index, reason: String(error), preferred: true });
      }
    }
  } else {
    try {
      const document = await readActiveDocument(path);
      tabs = document ? [createOpenDocumentTab(documentInputFromContent(document))] : [];
    } catch (error) {
      // When opening a damaged session, a missing last-active file should not also hide
      // every other chapter. Leave the navigator accessible without inventing any content.
      const { active_story_id: storyId, active_document_id: documentId } = workspace;
      if (!workspace.session_warning || !storyId || !documentId) throw error;
      unavailable.push({
        index: 0,
        preferred: true,
        reason: String(error),
        tab: { id: documentTabId(storyId, documentId), story_id: storyId, document_id: documentId },
      });
      tabs = [];
    }
  }
  const active = tabs.find((tab) => tab.id === workspace.active_tab_id) ?? tabs[0] ?? null;
  return { workspace, tabs, active, unavailable };
}

/** Coordinate application state and the workspace's local document operations. */
function App() {
  const project = useAppStore((state) => state.project);
  const setProject = useAppStore((state) => state.setProject);
  const recentProjects = useStartFromHomeStore((state) => state.recentProjects);
  const recentProjectsError = useStartFromHomeStore((state) => !!state.error);
  const [closeFailed, setCloseFailed] = useState(false);
  const [closeAttempt, setCloseAttempt] = useState(0);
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
  const savingTargets = useRef(new Map<string, Promise<SaveResult>>());
  const saveFailures = useRef(new Map<string, string>());
  // Recovered drafts and unsuccessful batch rows require an explicit save or a fresh edit.
  const reviewGeneration = useRef(new Map<string, number>());
  const closeDecisions = useRef(new Map<string, number>());
  const transitionEpoch = useRef(0);
  const pendingOpen = useRef(false);
  const [workspaceGeneration, setWorkspaceGeneration] = useState(0);
  // Keep a session alive until the replacement succeeds, including reopening the same path.
  const [draftSession, setDraftSession] = useState(() => new DraftSession());
  const draftDecision = useRef(0);
  const [privateClose, setPrivateClose] = useState<{
    intent: DirtyCloseIntent;
    revision: number;
    labels: string[];
    saving: boolean;
  } | null>(null);
  const batchBusy = useRef(false);
  // A synchronous guard also covers calls between a close decision and the next React render.
  const closeBusy = useRef(false);
  const canSave = useCallback((intent: SaveIntent) => {
    return closeBusy.current === (intent === 'close') && batchBusy.current === (intent === 'batch');
  }, []);
  const [batchReport, setBatchReport] = useState<BatchOutcome[]>([]);
  const reportOperation = useRef<string | undefined>(undefined);
  const [batchRefresh, setBatchRefresh] = useState(0);
  const [rescuePath, setRescuePath] = useState<string | null>(null);
  const [unavailableTabs, renderMissing] = useState<UnavailableTab[]>([]);
  // Hydration can settle several reads between renders. Resolve each against the current slots,
  // including any position changes caused by the author closing or deleting a tab.
  const missingSlots = useRef<UnavailableTab[]>([]);
  const setUnavailableTabs = useCallback(
    (change: UnavailableTab[] | ((rows: UnavailableTab[]) => UnavailableTab[])) => {
      const next = typeof change === 'function' ? change(missingSlots.current) : change;
      missingSlots.current = next;
      renderMissing(next);
    },
    [],
  );
  const hydrationScope = useRef<ProjectWorkspace | null>(null);
  const [sessionWarning, setSessionWarning] = useState<string | null>(null);
  const [sessionError, setSessionError] = useState<string | null>(null);
  const persistedSession = useRef<string | null>(null);
  const sessionWrites = useRef(Promise.resolve(true));
  const sessionWriteNumber = useRef(0);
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
    // A completed connection failure carries the refreshed profile, just like a successful
    // check. Apply both together so the composer cannot keep showing an earlier passing test.
    const failure = result.capability_result.status === 'failed'
      ? result.capability_result.warnings[0] || 'Connection test failed. Check the model profile.'
      : null;
    setModelProfileError(failure);
    setModelProfileTestResult({
      profile_id: result.capability_result.model_profile_id,
      status: result.capability_result.status,
      message: failure ?? `Capabilities recorded: structured ${result.capability_result.structured_output_reliability}; long-form ${result.capability_result.long_form_suitability}.`,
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

  // A merge keeps the reviewed disk baseline separate from the new unsaved text.
  const adoptDraft = useCallback(
    (current: OpenDocumentTab, draft: EditorDraft, reload: boolean, baseline?: EditorDraft) => {
      const saved = reload ? draft : baseline;
      // Restore is a review action. Leave the recovered generation unsaved until save or another edit.
      if (!reload) reviewGeneration.current.set(current.id, current.generation + 1);
      if (saved) setLaunchError(null);
      setOpenDocumentTabs((tabs) =>
        tabs.map((tab) =>
          tab !== current
            ? tab
            : {
                ...tab,
                title: draft.title,
                content: draft.content,
                revisionSource: draft.revisionSource,
                revisionSummary: draft.revisionSummary,
                generation: tab.generation + 1,
                revisionGeneration: tab.generation + 1,
                dirty: !reload,
                wordCount: countWords(draft.content),
                sceneCount: countScenes(draft.content),
                diskVersion: draft.diskVersion ?? tab.diskVersion,
                ...recoveryAncestor(tab, draft, saved),
                // Recovery, reload and merge start a fresh editor lifetime even when the
                // visible text happens to match an existing undo stack.
                historyUndoDepth: 0,
                savedUndoDepth: 0,
                reloadEpoch: (tab.reloadEpoch ?? 0) + 1,
                entityLinks: saved ? saved.entityLinks : tab.entityLinks,
              },
        ),
      );
    },
    [setOpenDocumentTabs],
  );
  const {
    checkpointTab,
    sessionFor,
    clearCheckpoint,
    dialog: recoveryDialog,
    status: recoveryStatus,
  } = useDraftProtection(
    project,
    openDocumentTabs,
    latestTabs,
    activeDocumentTabId,
    adoptDraft,
    setLaunchError,
    saveFailures,
    workspace?.resolved_root,
  );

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
  const session = projectTabSession(openDocumentTabs, activeDocumentTabId, unavailableTabs);
  const workspaceRootPath = workspace?.root_path ?? null;

  // Serialize writes and drop intermediate projections. Text edits have the same session string
  // and do not reschedule this effect. A late acknowledgement must never change editor focus.
  const persistWorkspaceOpenTabs = useCallback(() => {
    if (!project || workspaceRootPath !== project.path) return Promise.resolve(true);
    const sequence = ++sessionWriteNumber.current;
    const work = sessionWrites.current.then(async () => {
      if (useAppStore.getState().project !== project) return false;
      if (sequence !== sessionWriteNumber.current) return true;
      if (session === persistedSession.current) {
        setSessionError(null);
        return true;
      }
      try {
        const { identities, activeTabId } = JSON.parse(session);
        await saveWorkspaceOpenTabs(project.path, identities, activeTabId);
        if (useAppStore.getState().project !== project) return false;
        persistedSession.current = session;
        setSessionError(null);
        return true;
      } catch (error) {
        if (useAppStore.getState().project === project) setSessionError(String(error));
        return false;
      }
    });
    sessionWrites.current = work;
    return work;
  }, [project, session, workspaceRootPath]);

  useEffect(() => {
    const timer = window.setTimeout(() => void persistWorkspaceOpenTabs(), 75);
    return () => window.clearTimeout(timer);
  }, [persistWorkspaceOpenTabs]);

  // A deliberate new selection supersedes a missing tab's preferred selection, while
  // its saved position and retry action survive until the document can be opened.
  const pendingDocumentOpen = useRef(0);
  const acknowledgeTabChoice = useCallback(
    (id: string) => {
      // A delayed world read must never steal focus from a newer explicit selection.
      pendingDocumentOpen.current++;
      setUnavailableTabs((missing) =>
        missing.length
          ? missing
              .filter((row) => row.tab.id !== id)
              .map((row) => (row.preferred ? { ...row, preferred: false } : row))
          : missing,
      );
    },
    [setUnavailableTabs],
  );

  const focusOpenTab = useCallback(
    (tab: OpenDocumentTab) => {
      acknowledgeTabChoice(tab.id);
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
    },
    [acknowledgeTabChoice],
  );

  // Start background reads only after the preferred document has reached the workspace.
  // A project object is unique even when reopening the same directory in this window.
  useEffect(() => {
    const scope = hydrationScope.current;
    if (!project || !scope) return;
    const queue = missingSlots.current.filter((slot) => slot.loading).map((slot) => slot.tab);
    if (!queue.length) return;
    let disposed = false;
    const current = () => !disposed && useAppStore.getState().project === project;
    void readSessionTabs(queue, null, async (tab) => {
      if (!current()) return;
      try {
        const loaded = await readSessionTab(project.path, tab, scope);
        if (!current()) return;
        const missing = missingSlots.current;
        const pos = missing.findIndex((row) => row.tab.id === tab.id && row.loading);
        if (pos < 0) return;
        const tabs = latestTabs.current;
        setUnavailableTabs(missing.filter((row) => row.tab.id !== tab.id));
        if (tabs.some((open) => open.id === tab.id)) return;
        const next = [...tabs];
        next.splice(missing[pos].index - pos, 0, loaded);
        setOpenDocumentTabs(next);
        // When the preferred tab was unreadable, leave its selection reserved for retry.
        if (!tabs.length) {
          setActiveDocumentTabId(loaded.id);
          setActiveDocument(documentContentFromTab(loaded));
          setDocumentTitle(loaded.title);
          setDocumentContent(loaded.content);
          setWorkspace(
            (previous) =>
              previous && {
                ...previous,
                active_tab_id: loaded.id,
                active_story_id: loaded.storyId,
                active_document_id: loaded.documentId,
              },
          );
        }
      } catch (error) {
        if (current())
          setUnavailableTabs((rows) =>
            rows.map((row) =>
              row.tab.id === tab.id && row.loading
                ? { ...row, loading: false, reason: String(error) }
                : row,
            ),
          );
      }
    });
    return () => {
      disposed = true;
    };
  }, [project, setOpenDocumentTabs, setUnavailableTabs]);

  // A retry inserts only its own identity, using current drafts rather than the original load.
  const retrySessionTab = useCallback(
    async (item: UnavailableTab, activate = false) => {
      if (!project) return;
      try {
        const scope = hydrationScope.current;
        if (!scope) return;
        const loaded = await readSessionTab(project.path, item.tab, scope);
        if (useAppStore.getState().project !== project) return;
        const existing = latestTabs.current.find((tab) => tab.id === loaded.id);
        if (!existing) {
          const next = [...latestTabs.current];
          const missingBefore = missingSlots.current.filter(
            (tab) => tab.index < item.index && !next.some((open) => open.id === tab.tab.id),
          ).length;
          next.splice(item.index - missingBefore, 0, loaded);
          setOpenDocumentTabs(next);
        }
        setUnavailableTabs((remaining) => remaining.filter((row) => row.tab.id !== loaded.id));
        if (activate || item.preferred || !activeDocumentTabId) focusOpenTab(existing ?? loaded);
      } catch (error) {
        if (useAppStore.getState().project !== project) return;
        setUnavailableTabs((remaining) =>
          remaining.map((row) =>
            row.tab.id === item.tab.id ? { ...row, reason: String(error) } : row,
          ),
        );
      }
    },
    [activeDocumentTabId, focusOpenTab, project, setOpenDocumentTabs, setUnavailableTabs],
  );

  const activateLoadedDocument = useCallback(
    (document: ProjectDocumentContent) => {
      const input = documentInputFromContent(document);
      const tab = createOpenDocumentTab(input);
      acknowledgeTabChoice(tab.id);
      setActiveDocument(document);
      setDocumentTitle(document.title);
      setDocumentContent(document.content);
      setDocumentDirty(false);
      setSavingDocument(false);
      setOpenDocumentTabs((currentTabs) => upsertOpenDocumentTab(currentTabs, input));
      setActiveDocumentTabId(tab.id);
    },
    [acknowledgeTabChoice, setOpenDocumentTabs],
  );

  const activateLoadedWorldEntry = useCallback(
    (details: WorldEntryDetails) => {
      const input = documentInputFromWorldEntryDetails(details);
      const tab = createOpenDocumentTab(input);
      acknowledgeTabChoice(tab.id);
      const document = documentContentFromTab(tab);
      setActiveDocument(document);
      setDocumentTitle(tab.title);
      setDocumentContent(tab.content);
      setDocumentDirty(false);
      setSavingDocument(false);
      setOpenDocumentTabs((currentTabs) => upsertOpenDocumentTab(currentTabs, input));
      setActiveDocumentTabId(tab.id);
      setWorkspace((current) => current && ({
        ...current,
        active_story_id: null,
        active_document_id: null,
        active_tab_id: tab.id,
      }));
    },
    [acknowledgeTabChoice, setOpenDocumentTabs],
  );

  // Native deletion has already committed. A missing fallback must not leave the old
  // owner's tab on screen or discard an edit made during the asynchronous read.
  const applyWorkspaceAfterDelete = useCallback(
    async (nextWorkspace: ProjectWorkspace, target: DeleteTarget) => {
      if (!project || useAppStore.getState().project !== project) return;
      const preferred = nextWorkspace.active_tab_id;
      const story = nextWorkspace.active_story_id;
      const document = nextWorkspace.active_document_id;
      const fallback =
        nextWorkspace.open_tabs?.find((tab) => tab.id === preferred) ??
        (story && document
          ? {
              id: `${story}:${document}`,
              kind: 'manuscript' as const,
              story_id: story,
              document_id: document,
            }
          : null);
      let loaded: OpenDocumentTab | undefined;
      let failed: UnavailableTab | undefined;
      if (fallback && !latestTabs.current.some((tab) => tab.id === fallback.id)) {
        try {
          loaded = await readSessionTab(project.path, fallback, nextWorkspace);
        } catch (error) {
          failed = {
            tab: fallback,
            index: Math.max(
              0,
              nextWorkspace.open_tabs?.findIndex((tab) => tab.id === fallback.id) ?? 0,
            ),
            reason: String(error),
            preferred: true,
          };
        }
      }
      if (useAppStore.getState().project !== project) return;
      const nextTabs = survivingTabs(latestTabs.current, target);
      if (loaded && !nextTabs.some((tab) => tab.id === loaded.id)) nextTabs.push(loaded);
      const nextActiveTab = nextTabs.find((tab) => tab.id === fallback?.id) ?? nextTabs[0];
      setUnavailableTabs((rows) => {
        const remaining = rows.filter(
          ({ tab }) =>
            !deletedSessionTab(tab, target) && !nextTabs.some((open) => open.id === tab.id),
        );
        if (
          failed &&
          !remaining.some(({ tab }) => tab.id === failed.tab.id) &&
          !nextTabs.some((tab) => tab.id === failed.tab.id)
        )
          remaining.push(failed);
        return remaining;
      });
      if (deletionBlocked(nextTabs, target)) {
        setLaunchError('A newer draft remains open. Restore the deleted work before saving it.');
      }
      setWorkspace(nextWorkspace);
      setOpenDocumentTabs(nextTabs);
      setActiveDocumentTabId(nextActiveTab?.id ?? null);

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
    [setOpenDocumentTabs, setUnavailableTabs, project],
  );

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
        saveFailures.current.set(tabToSave.id, 'Document title is required before saving.');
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
          const saved = await saveWorldNotes(project.path, {
            projectId: project.id,
            resolvedRoot: workspace?.resolved_root,
            entryId,
            name: tabToSave.title,
            notes: tabToSave.content,
            diskVersion: tabToSave.diskVersion,
            revisionSource: tabToSave.revisionSource,
            revisionSummary: tabToSave.revisionSummary,
          });
          if (useAppStore.getState().project !== project) return null;
          savedInput = documentInputFromWorldEntryDetails(saved);
          setWorkspace((current) =>
            current
              ? {
                  ...current,
                  world_entries: current.world_entries?.map((entry) =>
                    entry.id === entryId ? saved.entry : entry,
                  ),
                }
              : current,
          );
        } else {
          if (!tabToSave.storyId || !tabToSave.documentId) {
            throw new Error('Document id is required before saving manuscript text.');
          }
          const saved = await saveManuscriptText(project.path, {
            projectId: project.id,
            resolvedRoot: workspace?.resolved_root,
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
        saveFailures.current.delete(tabToSave.id);
        const acknowledgement: SaveResult = {
          status: 'saved',
          committedVersion: savedInput.diskVersion ?? undefined,
        };
        if (current?.dirty) {
          if (!(await checkpointTab(current)))
            acknowledgement.reason = 'Could not protect the newer changes. Review recovery.';
        } else if (current?.diskVersion && !(await clearCheckpoint(current))) {
          acknowledgement.reason =
            'Could not clear the private recovery copy. Open this tab and retry the recovery update.';
        }
        return acknowledgement;
      } catch (err: unknown) {
        if (useAppStore.getState().project !== project) return null;
        saveFailures.current.set(tabToSave.id, String(err));
        setLaunchError(String(err));
        setOpenDocumentTabs((tabs) =>
          tabs.map((tab) =>
            tab.id === tabToSave.id
              ? { ...tab, saving: false, pendingClose: false, submittedGeneration: null }
              : tab,
          ),
        );
        const current = latestTabs.current.find((tab) => tab.id === tabToSave.id);
        if (current?.dirty && !(await checkpointTab(current)))
          saveFailures.current.set(tabToSave.id, String(err) + ' Could not protect the draft.');
        return null;
      } finally {
        if (savingActiveTab && useAppStore.getState().project === project) setSavingDocument(false);
      }
    },
    [
      activeDocumentTabId,
      project,
      setOpenDocumentTabs,
      checkpointTab,
      clearCheckpoint,
      workspace?.resolved_root,
    ],
  );

  // Queue only this target. A second save uses the first acknowledgement as its disk precondition.
  const saveOpenDocumentTab = useCallback(
    async (submitted: OpenDocumentTab, intent: SaveIntent = 'manual'): Promise<SaveResult> => {
      if (!project || !canSave(intent))
        return { status: 'skipped', reason: 'A save or close is pending.' };
      const key = JSON.stringify([project.path, submitted.id]);
      const prior = savingTargets.current.get(key);
      const work = (async (): Promise<SaveResult> => {
        const previous = prior && (await prior);
        if (previous?.status === 'failed') return previous;
        const current = latestTabs.current.find((tab) => tab.id === submitted.id);
        // A queued write can inherit an acknowledged baseline, never another generation's text.
        if (
          !canSave(intent) ||
          !current ||
          current.generation !== submitted.generation ||
          current.undoLifetime !== submitted.undoLifetime ||
          current.title !== submitted.title ||
          current.content !== submitted.content ||
          useAppStore.getState().project !== project
        )
          return { status: 'skipped', reason: 'Draft changed during Save All. Review and retry.' };
        if (!current.dirty)
          return previous?.status === 'saved'
            ? previous
            : { status: 'saved', committedVersion: current.diskVersion ?? undefined };
        const source =
          intent === 'automatic' && !current.revisionSource
            ? { ...current, revisionSource: 'autosave', revisionSummary: 'Automatic save' }
            : current;
        return (
          (await writeSubmittedTab(source, intent === 'close')) ?? {
            status: 'failed',
            reason: saveFailures.current.get(submitted.id) ?? 'Could not save the document.',
          }
        );
      })();
      savingTargets.current.set(key, work);
      try {
        return await work;
      } finally {
        if (savingTargets.current.get(key) === work) savingTargets.current.delete(key);
      }
    },
    [project, writeSubmittedTab, canSave],
  );

  const [finishingClose, setFinishingClose] = useState(false);
  const mode = useAcknowledgedAutosave();
  const timers = useRef<ReturnType<typeof createAutosaveTimers> | null>(null);
  const protectLatest = useEffectEvent((id: string, generation: number) => {
    const tab = latestTabs.current.find((t) => t.id === id);
    if (tab?.dirty && tab.generation === generation) return checkpointTab(tab);
  });
  const saveLatest = useEffectEvent((id: string, generation: number) => {
    const tab = latestTabs.current.find((t) => t.id === id);
    if (
      !tab?.dirty ||
      tab.generation !== generation ||
      !tab.diskVersion ||
      !canSave('automatic') ||
      saveFailures.current.has(id) ||
      reviewGeneration.current.get(id) === generation ||
      !tab.title.trim()
    )
      return;
    void saveOpenDocumentTab(tab, 'automatic');
  });
  useEffect(() => {
    const clock = createAutosaveTimers(
      (id, generation) => protectLatest(id, generation),
      (id, generation) => saveLatest(id, generation),
    );
    timers.current = clock;
    saveFailures.current.clear();
    reviewGeneration.current.clear();
    return () => {
      clock.dispose();
      timers.current = null;
    };
  }, [project]);
  useEffect(() => {
    const dirty = new Set<string>();
    for (const tab of openDocumentTabs) {
      if (!tab.dirty) {
        saveFailures.current.delete(tab.id);
        reviewGeneration.current.delete(tab.id);
        continue;
      }
      dirty.add(tab.id);
      timers.current?.sync(
        tab.id,
        tab.generation,
        dirtyCloseFlow || privateClose || finishingClose ? 'manual' : mode,
        tab.content.length,
      );
    }
    timers.current?.retain(dirty);
    for (const id of saveFailures.current.keys())
      if (!dirty.has(id)) saveFailures.current.delete(id);
    for (const id of reviewGeneration.current.keys())
      if (!dirty.has(id)) reviewGeneration.current.delete(id);
  }, [openDocumentTabs, mode, project, dirtyCloseFlow, privateClose, finishingClose]);
  useEffect(() => {
    if (!activeDocumentTabId) return;
    const blur = () => timers.current?.blur(activeDocumentTabId);
    const editorBlur = (event: InstanceType<typeof window.FocusEvent>) => {
      if (
        event.target instanceof window.Element &&
        event.target.closest('.cm-content,.functional-title-input')
      )
        blur();
    };
    document.addEventListener('focusout', editorBlur);
    window.addEventListener('blur', blur);
    return () => {
      document.removeEventListener('focusout', editorBlur);
      window.removeEventListener('blur', blur);
    };
  }, [activeDocumentTabId, mode]);

  const saveActiveDocument = useCallback(async () => {
    if (!activeOpenTab) return false;
    return (await saveOpenDocumentTab(activeOpenTab)).status === 'saved';
  }, [activeOpenTab, saveOpenDocumentTab]);

  // Protect the whole batch before the first project write. Stop after a failure so the author
  // can review its cause, while later tabs remain protected and individually accounted for.
  const saveAllOpenDocuments = useCallback(async () => {
    if (!project || !canSave('manual') || useAppStore.getState().project !== project) return false;
    const submitted = latestTabs.current.filter((tab) => tab.dirty);
    if (!submitted.length) return !latestTabs.current.some((tab) => tab.dirty);
    batchBusy.current = true;
    const clock = timers.current;
    clock?.pause();
    setBatchReport([]);
    reportOperation.current = undefined;
    try {
      const protectedTabs = await Promise.all(submitted.map((tab) => checkpointTab(tab)));
      if (useAppStore.getState().project !== project) return false;
      const results: BatchOutcome[] = submitted.map(({ id, title }, index) => ({
        id,
        title,
        status: protectedTabs[index] ? 'skipped' : 'failed',
        reason: protectedTabs[index]
          ? 'Another draft could not be protected. Review and retry.'
          : 'Could not protect the draft before saving.',
      }));
      let batch: Awaited<ReturnType<typeof beginSaveBatch>> | undefined;
      if (protectedTabs.every(Boolean)) {
        try {
          batch = await beginSaveBatch(workspace, submitted, sessionFor);
        } catch (error) {
          for (const row of results)
            row.reason = 'Could not start the Save All record. ' + String(error);
        }
      }
      if (batch) {
        for (const [index, tab] of submitted.entries()) {
          if (useAppStore.getState().project !== project) return false;
          const row = results[index];
          const saved = await saveOpenDocumentTab(tab, 'batch');
          if (useAppStore.getState().project !== project) return false;
          row.reason = saved.reason;
          row.status =
            saved.status === 'failed' && /conflict/i.test(saved.reason ?? '')
              ? 'conflicted'
              : saved.status;
          try {
            await batch.record(row, saved.committedVersion);
          } catch (error) {
            row.reason = [row.reason, 'Could not update the Save All record.', String(error)]
              .filter(Boolean)
              .join(' ');
          }
          if (row.status === 'failed' || row.status === 'conflicted') {
            for (const skipped of results.slice(index + 1))
              skipped.reason =
                'An earlier document could not be saved. Retry this document separately.';
            break;
          }
        }
        try {
          await batch.finish(reconcileBatch(results, latestTabs.current));
        } catch (error) {
          results[0].reason = [
            results[0].reason,
            'Could not finish the Save All record.',
            String(error),
          ]
            .filter(Boolean)
            .join(' ');
        }
      }
      if (useAppStore.getState().project !== project) return false;
      // Do not let an unexpired timer silently retry a failed or skipped snapshot.
      for (const [index, tab] of submitted.entries()) {
        if (results[index].status !== 'saved') reviewGeneration.current.set(tab.id, tab.generation);
      }
      // Recording the final result is asynchronous too. Typing during that write counts.
      const final = reconcileBatch(results, latestTabs.current);
      reportOperation.current = batch?.operation;
      setBatchReport(final);
      if (batch) setBatchRefresh((value) => value + 1);
      return final.every((row) => row.status === 'saved' && !row.reason);
    } finally {
      batchBusy.current = false;
      clock?.resume();
    }
  }, [canSave, checkpointTab, project, saveOpenDocumentTab, sessionFor, workspace]);

  // Retry only the versioned, outstanding generation explicitly reviewed by the author.
  // The original receipt remains historical evidence even when this separate save succeeds.
  const retryBatchTarget = useCallback(
    async (batch: SaveReceipt, target: BatchTarget, submitted: OpenDocumentTab) => {
      const stale = 'The draft, project or disk changed. Compare again before retrying.';
      if (!project || !workspace || !canSave('manual')) return stale;
      const key = JSON.stringify([project.path, target.id]);
      const unchanged = () =>
        useAppStore.getState().project === project &&
        latestTabs.current.find((tab) => tab.id === target.id) === submitted &&
        !savingTargets.current.has(key);
      if (!unchanged()) return stale;
      batchBusy.current = true;
      const clock = timers.current;
      clock?.pause();
      try {
        const rows = await compareSaveBatch(workspace, batch, [submitted]);
        const row = rows.find((item) => item.id === target.id);
        if (!row || !unchanged() || !canRetryBatchTarget(target, row, submitted)) return stale;
        if (!(await checkpointTab(submitted))) return 'Could not protect the draft. Retry stopped.';
        if (!unchanged()) return stale;
        const saved = await saveOpenDocumentTab(submitted, 'batch');
        if (useAppStore.getState().project !== project) return stale;
        if (saved.status !== 'saved') {
          reviewGeneration.current.set(submitted.id, submitted.generation);
          return saved.reason ?? 'Retry stopped. Compare again.';
        }
        // A previous receipt may concern the same tab as a newer, independent batch.
        const current = latestTabs.current.find((tab) => tab.id === submitted.id);
        const reason = [saved.reason, current?.dirty && 'Newer changes are still unsaved.']
          .filter(Boolean)
          .join(' ');
        if (reportOperation.current === batch.operation)
          setBatchReport((previous) =>
            previous.map((result) =>
              result.id === submitted.id ? { ...result, status: 'saved', reason } : result,
            ),
          );
        return reason || 'Retry saved. Compare again to verify the current disk version.';
      } finally {
        batchBusy.current = false;
        clock?.resume();
      }
    },
    [canSave, checkpointTab, project, saveOpenDocumentTab, workspace],
  );

  const createProjectStory = useCallback(
    async (input: CreateStoryInput) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const result = await createStory(project.path, input);
        if (useAppStore.getState().project !== project) return;
        setWorkspace(result.workspace);
        activateLoadedDocument(result.activeDocument);
        void loadRecentProjects();
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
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
        const result = await updateStoryMetadata(
          project.path,
          input,
          workspace?.stories.find((story) => story.id === input.storyId),
        );
        if (useAppStore.getState().project !== project) return;
        setWorkspace(result.workspace);
        void loadRecentProjects();
      } catch (err: unknown) {
        setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project, workspace],
  );

  // Recheck the current tab generation after confirmation, immediately before dispatch.
  const deleteProjectItem = useCallback(
    async (target: DeleteTarget, remove: (path: string) => Promise<ProjectWorkspace>) => {
      if (!project || useAppStore.getState().project !== project) return;
      if (deletionBlocked(latestTabs.current, target)) throw new Error(deletionWarning);
      try {
        setLaunchError(null);
        const nextWorkspace = await remove(project.path);
        await applyWorkspaceAfterDelete(nextWorkspace, target);
        if (useAppStore.getState().project === project) void loadRecentProjects();
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [applyWorkspaceAfterDelete, loadRecentProjects, project],
  );

  const deleteProjectStory = useCallback(
    (storyId: string) => deleteProjectItem({ storyId }, (path) => deleteStory(path, storyId)),
    [deleteProjectItem],
  );

  const deleteProjectDocument = useCallback(
    (storyId: string, documentId: string) =>
      deleteProjectItem({ storyId, documentId }, (path) =>
        deleteDocument(path, storyId, documentId),
      ),
    [deleteProjectItem],
  );

  const saveProjectCalendar = useCallback(
    async (calendar: CalendarConfiguration, review: WorldLibraryGuard | null) => {
      if (!project || useAppStore.getState().project !== project) {
        throw new Error('Reopen the project before editing the world library.');
      }
      const guard = requireLibraryReview(project.id, workspace, review);
      try {
        setLaunchError(null);
        const result = await updateCalendarConfiguration(project.path, calendar, guard);
        if (useAppStore.getState().project !== project) return null;
        setWorkspace((current) =>
          current?.project_id === guard.expected_project_id &&
          current.resolved_root === guard.expected_root
            ? { ...current, calendar: result.calendar, calendar_version: result.workspace.calendar_version }
            : current,
        );
        return result;
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [project, workspace],
  );

  // A pending timeline response may arrive after an editor save or project switch.
  // Publish only its own slice, preserving the newer tabs and unrelated workspace data.
  const timelineOwner = useMemo<TimelineOwner | null>(
    () =>
      project && workspace?.project_id === project.id && workspace.resolved_root
        ? {
            project_path: project.path,
            project_id: project.id,
            resolved_root: workspace.resolved_root,
          }
        : null,
    [project, workspace?.project_id, workspace?.resolved_root],
  );
  const runTimelineChange = useCallback(
    async (operation: (owner: TimelineOwner) => Promise<TimelineEventsResult>) => {
      if (!timelineOwner || useAppStore.getState().project !== project) {
        throw new Error('Reopen this project before changing its timeline.');
      }
      const result = await operation(timelineOwner);
      if (useAppStore.getState().project !== project) return null;
      setWorkspace((current) =>
        current?.project_id === timelineOwner.project_id &&
        current.resolved_root === timelineOwner.resolved_root
          ? { ...current, timeline_events: result.events }
          : current,
      );
      return result;
    },
    [project, timelineOwner],
  );
  const createProjectTimelineEvent = useCallback(
    (event: TimelineEventDraft) => runTimelineChange((owner) => createTimelineEvent(owner, event)),
    [runTimelineChange],
  );
  const updateProjectTimelineEvent = useCallback(
    (event: TimelineEventRecord, reviewed: TimelineEventRecord) =>
      runTimelineChange((owner) => updateTimelineEvent(owner, event, reviewed)),
    [runTimelineChange],
  );
  const previewProjectTimelineEventRemoval = useCallback(
    async (reviewed: TimelineEventRecord) => {
      if (!timelineOwner || useAppStore.getState().project !== project) {
        throw new Error('Reopen this project before reviewing its timeline.');
      }
      const impact = await previewTimelineEventRemoval(timelineOwner, reviewed);
      return useAppStore.getState().project === project ? impact : null;
    },
    [project, timelineOwner],
  );
  const deleteProjectTimelineEvent = useCallback(
    (reviewed: TimelineEventRecord, impactVersion: string) =>
      runTimelineChange((owner) => deleteTimelineEvent(owner, reviewed, impactVersion)),
    [runTimelineChange],
  );
  const refreshProjectTimelineEvents = useCallback(
    () => runTimelineChange(listTimelineEvents),
    [runTimelineChange],
  );

  const createProjectChapter = useCallback(
    async (input: CreateChapterInput) => {
      if (!project) return;

      try {
        setLaunchError(null);
        const result = await createChapter(project.path, input);
        if (useAppStore.getState().project !== project) return;
        setWorkspace(result.workspace);
        activateLoadedDocument(result.activeDocument);
        void loadRecentProjects();
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [activateLoadedDocument, loadRecentProjects, project],
  );

  const renameProjectChapter = useCallback(
    async (input: RenameChapterInput) => {
      if (!project || !workspace) return;

      try {
        setLaunchError(null);
        const submitted = latestTabs.current;
        const result = await renameChapter(project.path, input, workspace, submitted);
        if (useAppStore.getState().project !== project) return;
        setWorkspace(result.workspace);
        // The tab supplies the displayed title and prose, even if focus changed meanwhile.
        setOpenDocumentTabs((tabs) =>
          applyChapterVersionChanges(tabs, submitted, result.versions, {
            id: documentTabId(input.storyId, input.documentId),
            title: result.document.title,
          }),
        );
        void loadRecentProjects();
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project, setOpenDocumentTabs, workspace],
  );

  /** Acknowledge only the versions sent for review. Typing that races the native write
   * keeps its old baseline, which forces conflict review on the next normal save. */
  const publishSceneChange = useCallback(
    async (request: SceneRequest, token: string) => {
      if (
        !project ||
        !workspace ||
        project !== useAppStore.getState().project ||
        request.project !== workspace.project_id
      )
        throw Error('The active project has changed.');
      const submitted = latestTabs.current;
      checkSceneTabs(request, submitted);
      const result = await applyScene(project.path, request, token);
      if (
        project !== useAppStore.getState().project ||
        result.workspace.project_id !== request.project
      )
        return;
      setOpenDocumentTabs((tabs) =>
        tabs.map((tab) => {
          const doc = result.documents.find(
            (d) => d.story_id === tab.storyId && d.document_id === tab.documentId,
          );
          const prior = submitted.find((item) => item.id === tab.id);
          if (
            !doc ||
            !prior ||
            tab.dirty ||
            tab.saving ||
            tab.pendingClose ||
            prior.generation !== tab.generation ||
            prior.diskVersion !== tab.diskVersion
          )
            return tab;
          const next = createOpenDocumentTab(documentInputFromContent(doc));
          return {
            ...next,
            generation: tab.generation + 1,
            revisionGeneration: tab.generation + 1,
            reloadEpoch: (tab.reloadEpoch ?? 0) + 1,
          };
        }),
      );
      setWorkspace((current) =>
        current && current.project_id === request.project
          ? { ...current, documents: result.workspace.documents }
          : current,
      );
    },
    [project, workspace, setOpenDocumentTabs],
  );

  const reorderProjectChapters = useCallback(
    async (input: ReorderChaptersInput) => {
      if (!project || !workspace) return;

      try {
        setLaunchError(null);
        const submitted = latestTabs.current;
        const result = await reorderChapters(project.path, input, workspace, submitted);
        if (useAppStore.getState().project !== project) return;
        setWorkspace(result.workspace);
        setOpenDocumentTabs((tabs) => applyChapterVersionChanges(tabs, submitted, result.versions));
        void loadRecentProjects();
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project, setOpenDocumentTabs, workspace],
  );

  const saveProjectWorldCategories = useCallback(
    async (categories: WorldCategoryDraft[], review: WorldLibraryGuard | null) => {
      if (!project || useAppStore.getState().project !== project) {
        throw new Error('Reopen the project before editing the world library.');
      }
      const guard = requireLibraryReview(project.id, workspace, review);

      try {
        setLaunchError(null);
        const result = await saveWorldCategories(project.path, categories, guard);
        if (useAppStore.getState().project !== project) return;
        setWorkspace((current) =>
          current?.project_id === guard.expected_project_id &&
          current.resolved_root === guard.expected_root
            ? { ...current, world_categories: result.categories, world_categories_version: result.workspace.world_categories_version }
            : current,
        );
        void loadRecentProjects();
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project, workspace],
  );

  const createProjectWorldEntry = useCallback(
    async (input: CreateWorldEntryInput, review: WorldLibraryGuard | null) => {
      if (!project || useAppStore.getState().project !== project) {
        throw new Error('Reopen the project before editing the world library.');
      }
      const guard = requireLibraryReview(project.id, workspace, review);

      try {
        setLaunchError(null);
        const result = await createWorldEntry(project.path, input, guard);
        if (useAppStore.getState().project !== project) return;
        setWorkspace((current) =>
          current?.project_id === guard.expected_project_id &&
          current.resolved_root === guard.expected_root
            ? {
                ...current,
                world_entries: [
                  ...(current.world_entries ?? []).filter((row) => row.id !== result.entry.id),
                  result.entry,
                ],
              }
            : current,
        );
        void loadRecentProjects();
        return result.entry;
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project, workspace],
  );

  // Bind confirmation to all three source files. A previously opened tab must agree too.
  const previewWorldEntryDelete = useCallback(
    async (entryId: string) => {
      if (!project || useAppStore.getState().project !== project || !workspace?.resolved_root) {
        throw new Error('Reopen the project before deleting this entry.');
      }
      const snapshot = await readWorldTab(project.path, entryId, project.id, workspace.resolved_root);
      if (useAppStore.getState().project !== project) return null;
      if (deletionBlocked(latestTabs.current, { entryId })) throw new Error(deletionWarning);
      requireFinishedFactDrafts(draftSession, factDraftIdentity(workspace.root_path, workspace, entryId));
      const tab = latestTabs.current.find((item) => item.entryId === entryId);
      if (snapshot.entry.id !== entryId || (tab && tab.diskVersion !== snapshot.disk_version)) {
        throw new Error('The entry changed. Reopen it and review the current version before deleting.');
      }
      const guard = requireLibraryReview(project.id, workspace, reviewedLibrary(workspace, snapshot.disk_version));
      return { guard, title: snapshot.entry.name, factCount: snapshot.fact_count };
    },
    [draftSession, project, workspace],
  );

  const deleteProjectWorldEntry = useCallback(
    (entryId: string, review: WorldLibraryGuard | null) => {
      const guard = requireLibraryReview(project?.id ?? '', workspace, review);
      return deleteProjectItem({ entryId }, (path) => {
        requireFinishedFactDrafts(draftSession, factDraftIdentity(workspace?.root_path ?? path, workspace, entryId));
        return deleteWorldEntry(path, entryId, guard);
      });
    },
    [deleteProjectItem, draftSession, project, workspace],
  );

  const readProjectWorldEntry = useCallback(
    async (entryId: string) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        const result = await readWorldEntry(project.path, entryId, undefined, {
          project_id: project.id, resolved_root: workspace?.resolved_root,
        });
        return useAppStore.getState().project === project ? result : null;
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [project, workspace?.resolved_root],
  );

  const readProjectEntityPeekCard = useCallback(
    async (entryId: string, viewYear?: number | null) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        const result = await readEntityPeekCard(project.path, entryId, viewYear);
        return useAppStore.getState().project === project ? result : null;
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [project],
  );

  const openProjectWorldEntryDocument = useCallback(
    async (entryId: string) => {
      if (!project) return;
      const sequence = ++pendingDocumentOpen.current;
      const targetTabId = worldEntryTabId(entryId);
      const unavailable = unavailableTabs.find((row) => row.tab.id === targetTabId);
      if (unavailable) return retrySessionTab(unavailable, true);
      const existingTab = openDocumentTabs.find((tab) => tab.id === targetTabId);
      if (existingTab) {
        focusOpenTab(existingTab);
        return;
      }

      try {
        setLaunchError(null);
        const details = await readWorldEntry(project.path, entryId, undefined, {
          project_id: project.id, resolved_root: workspace?.resolved_root,
        });
        if (sequence !== pendingDocumentOpen.current || useAppStore.getState().project !== project) return;
        if (details.entry.id !== entryId || details.entry.project_id !== project.id)
          throw new Error('The world entry changed while opening. Refresh the project.');
        const opened = latestTabs.current.find((tab) => tab.id === targetTabId);
        if (opened) return focusOpenTab(opened);
        activateLoadedWorldEntry(details);
        void loadRecentProjects();
      } catch (err: unknown) {
        if (sequence === pendingDocumentOpen.current && useAppStore.getState().project === project)
          setLaunchError(String(err));
      }
    },
    [
      workspace?.resolved_root,
      activateLoadedWorldEntry,
      focusOpenTab,
      loadRecentProjects,
      openDocumentTabs,
      project,
      retrySessionTab,
      unavailableTabs,
    ],
  );

  const saveProjectWorldEntry = useCallback(
    async (input: SaveWorldEntryInput) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        const result = await updateWorldEntry(project.path, {
          ...input,
          projectId: project.id,
          resolvedRoot: workspace?.resolved_root,
        });
        if (useAppStore.getState().project !== project) return null;
        setWorkspace(result.workspace);
        void loadRecentProjects();
        return result;
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [loadRecentProjects, project, workspace?.resolved_root],
  );

  const setProjectContextEntryPin = useCallback(
    async (entryId: string, pinned: boolean) => {
      if (!project) return null;

      try {
        setLaunchError(null);
        const tab = latestTabs.current.find((item) => item.entryId === entryId);
        if (tab?.saving || tab?.pendingClose) throw Error('Wait for this entry to finish saving.');
        const diskVersion = tab
          ? tab.diskVersion
          : (await readWorldTab(project.path, entryId, project.id, workspace?.resolved_root))
              .disk_version;
        if (useAppStore.getState().project !== project) return null;
        const result = await setContextEntryPin(project.path, entryId, pinned, {
          projectId: project.id,
          resolvedRoot: workspace?.resolved_root,
          diskVersion,
        });
        if (useAppStore.getState().project !== project) return null;
        setWorkspace((current) =>
          current
            ? {
                ...current,
                world_entries: current.world_entries?.map((entry) =>
                  entry.id === entryId ? result.entry : entry,
                ),
              }
            : current,
        );
        // An in-flight author edit belongs to the tab, never to the pin acknowledgement.
        const input = documentInputFromWorldEntryDetails(result);
        setOpenDocumentTabs((tabs) =>
          tabs.map((candidate) => acknowledgeWorldMemory(candidate, input, diskVersion)),
        );
        return result;
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
        throw err;
      }
    },
    [project, setOpenDocumentTabs, workspace?.resolved_root],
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
      if (request.workflow === 'continue') return continueFromCursor(project.path, request);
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
          : documentInputFromWorldEntryDetails(await readWorldEntry(project.path, id, undefined, workspace));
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
    [focusOpenTab, project, setOpenDocumentTabs, workspace],
  );

  /** A metadata acknowledgement must not discard typing or switch back to a closed tab. */
  const synchronizeEntityLinks = useCallback(
    (
      result: {
        workspace: Pick<ProjectWorkspace, 'root_path' | 'project_id'>;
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
        project.id !== result.workspace.project_id ||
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
        project.id !== saved.entry.project_id ||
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
            // A receipt for one entry cannot supersede changes made to other entries meanwhile.
            world_entries: previous.world_entries?.map((entry) =>
              entry.id === saved.entry.id ? saved.entry : entry,
            ),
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
          continuityReviewNote(issue),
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
        const result = await proposeWorldEntryEdit(project.path, entryId, instruction, draft);
        return useAppStore.getState().project === project ? result : null;
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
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
        if (useAppStore.getState().project !== project) return null;
        setWorkspace(result.workspace);
        void loadRecentProjects();
        return result;
      } catch (err: unknown) {
        if (useAppStore.getState().project === project) setLaunchError(String(err));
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
      const sequence = ++pendingDocumentOpen.current;
      const targetTabId = documentTabId(storyId, documentId);
      const unavailable = unavailableTabs.find((row) => row.tab.id === targetTabId);
      if (unavailable) return retrySessionTab(unavailable, true);
      const existingTab = openDocumentTabs.find((tab) => tab.id === targetTabId);
      if (existingTab) {
        focusOpenTab(existingTab);
        return;
      }

      try {
        setLaunchError(null);
        const focusedDocument = await focusProjectDocument(project.path, storyId, documentId);
        if (sequence !== pendingDocumentOpen.current || useAppStore.getState().project !== project)
          return;
        const opened = latestTabs.current.find((tab) => tab.id === targetTabId);
        if (opened) return focusOpenTab(opened);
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
        if (sequence === pendingDocumentOpen.current && useAppStore.getState().project === project)
          setLaunchError(String(err));
      }
    },
    [
      activateLoadedDocument,
      focusOpenTab,
      loadRecentProjects,
      openDocumentTabs,
      project,
      retrySessionTab,
      unavailableTabs,
    ],
  );

  const applyClosedDocumentTab = useCallback(
    (tabId: string, sourceTabs = openDocumentTabs) => {
      const { tabs, nextActiveTabId } = closeOpenDocumentTabKeepingActive(
        sourceTabs,
        tabId,
        activeDocumentTabId,
      );
      // Unavailable rows use positions in the complete list. Translate the removed
      // visible index back to that list so later retries cannot reorder the session.
      const removed = sourceTabs.findIndex((tab) => tab.id === tabId);
      if (removed < 0) return;
      setUnavailableTabs((missing) =>
        missing.map((row, hiddenBefore) =>
          row.index - hiddenBefore > removed ? { ...row, index: row.index - 1 } : row,
        ),
      );
      setOpenDocumentTabs(tabs);
      setActiveDocumentTabId(nextActiveTabId);
      closeBusy.current = false;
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
    [setOpenDocumentTabs, setUnavailableTabs, activeDocumentTabId, focusOpenTab, openDocumentTabs],
  );

  // Make project navigation a two-phase operation. Collect decisions without clearing records,
  // then load off-screen and recheck the exact project and generations before committing.

  const completeDirtyCloseIntent = useCallback(
    async (intent: DirtyCloseIntent, closingId?: string) => {
      const epoch = transitionEpoch.current;
      const current = () =>
        epoch === transitionEpoch.current && useAppStore.getState().project === project;
      const unresolved = () =>
        (intent !== 'tab' && (draftSession.saving || draftDecision.current !== draftSession.revision)) ||
        latestTabs.current.some(
          (tab) =>
            (intent !== 'tab' || tab.id === closingId) &&
            (tab.saving || (tab.dirty && closeDecisions.current.get(tab.id) !== tab.generation)),
        );
      const cleared: OpenDocumentTab[] = [];
      pendingOpen.current = typeof intent === 'object' && intent.createName === undefined;
      setFinishingClose(true);
      try {
        if (intent !== 'tab' && !(await persistWorkspaceOpenTabs())) return;
        if (!current()) return;
        const target =
          typeof intent === 'object'
            ? intent.createName !== undefined
              ? await createProjectFromHome(intent.createName, intent.path)
              : await openExistingProject(intent.path)
            : null;
        if (!current()) return;
        const staged = target ? await loadProjectWorkspace(target.path, target.id) : null;
        const windowApi = intent === 'quit' ? await import('@tauri-apps/api/window') : null;
        if (!current()) return;
        if (unresolved()) throw new Error('New edits were made. Review them before continuing.');
        for (const tab of latestTabs.current) {
          if (!tab.dirty || (intent === 'tab' && tab.id !== closingId)) continue;
          // A later cleanup can take longer than the idle checkpoint delay. Stop this
          // generation's timer before clearing it so the old session cannot recreate the draft.
          timers.current?.remove(tab.id);
          if (!(await clearCheckpoint(tab)))
            throw new Error('Could not discard ' + tab.title + '.');
          cleared.push(tab);
          if (!current() || unresolved()) {
            throw new Error('New edits were made. Review them before continuing.');
          }
        }
        if (intent === 'tab' && closingId) {
          applyClosedDocumentTab(closingId, latestTabs.current);
          return;
        }
        if (windowApi) {
          allowNativeWindowCloseRef.current = true;
          await windowApi.getCurrentWindow().destroy();
          return;
        }

        const active = staged?.active ?? null;
        const nextTabs = staged?.tabs ?? [];
        const unavailable = staged?.unavailable ?? [];
        const nextWorkspace = staged?.workspace ?? null;
        // A healthy restored projection already exists on disk. Safe open leaves damaged state
        // untouched until the author actually changes the tab list or selection.
        persistedSession.current =
          nextWorkspace?.tabs_initialized || nextWorkspace?.session_warning
            ? projectTabSession(nextTabs, active?.id ?? null, unavailable)
            : null;
        hydrationScope.current = nextWorkspace;
        setUnavailableTabs(unavailable);
        setSessionWarning(nextWorkspace?.session_warning ?? null);
        setSessionError(null);
        setBatchReport([]);
        setOpenDocumentTabs(nextTabs);
        setWorkspace(
          nextWorkspace && {
            ...nextWorkspace,
            active_story_id: active?.storyId ?? null,
            active_document_id: active?.documentId ?? null,
            active_tab_id: active?.id ?? null,
          },
        );
        setWorkspaceGeneration((generation) => generation + 1);
        setDraftSession(new DraftSession());
        setActiveDocumentTabId(active?.id ?? null);
        setActiveDocument(active ? documentContentFromTab(active) : null);
        setDocumentTitle(active?.title ?? '');
        setDocumentContent(active?.content ?? '');
        setDocumentDirty(false);
        setSavingDocument(false);
        setCreateDialogOpen(false);
        setLaunchError(null);
        // Reopening the same path creates a distinct session even when the desktop UUID matches.
        setProject(target ? { ...target } : null);
        void loadAppModelProfiles();
        void loadRecentProjects();
      } catch (error) {
        if (!current()) return;
        allowNativeWindowCloseRef.current = false;
        // A failed native close or cleanup must leave even previously cleared drafts protected.
        for (const tab of cleared) {
          const latest = latestTabs.current.find((item) => item.id === tab.id);
          if (latest?.dirty) await checkpointTab(latest);
        }
        if (!current()) return;
        setLaunchError(String(error));
        if (typeof intent === 'object' && /save_conflict|save journal/i.test(String(error))) {
          setRescuePath(intent.path);
        }
      } finally {
        if (epoch === transitionEpoch.current) {
          pendingOpen.current = false;
          closeBusy.current = false;
          setDirtyCloseFlow(null);
          setFinishingClose(false);
        }
      }
    },
    [
      applyClosedDocumentTab,
      checkpointTab,
      clearCheckpoint,
      draftSession,
      loadAppModelProfiles,
      loadRecentProjects,
      persistWorkspaceOpenTabs,
      project,
      setOpenDocumentTabs,
      setUnavailableTabs,
      setProject,
    ],
  );

  const beginDirtyCloseFlow = useCallback(
    (intent: DirtyCloseIntent, closingId?: string, reviewed?: number) => {
      // Do not consume a draft just because its first prompt was approved. Cancellation
      // or a later failure must leave the original forms and their exact fields intact.
      if (privateClose && reviewed === undefined) return;
      // Ordinary reads are supersedable. Never interrupt a creation, save, cleanup or quit.
      const supersede =
        pendingOpen.current &&
        typeof intent === 'object' &&
        intent.createName === undefined &&
        !dirtyCloseFlow;
      if (batchBusy.current || (closeBusy.current && !supersede) || dirtyCloseFlow) {
        setLaunchError('Finish the current save or close request first.');
        return;
      }
      if (intent !== 'tab') {
        const labels = draftSession.labels();
        const { revision, saving } = draftSession;
        if (saving || (labels.length && reviewed !== revision)) {
          setPrivateClose({ intent, revision, labels, saving });
          return;
        }
        draftDecision.current = revision;
      }
      transitionEpoch.current++;
      if (supersede) {
        pendingOpen.current = false;
        closeBusy.current = false;
        setFinishingClose(false);
      }
      closeDecisions.current.clear();
      setLaunchError(null);
      const pending = latestTabs.current.filter((tab) => intent !== 'tab' || tab.id === closingId);
      if (
        pending.some(
          (tab) => tab.saving || savingTargets.current.has(JSON.stringify([project?.path, tab.id])),
        )
      ) {
        setLaunchError('Wait for the current save to finish, then try again.');
        return;
      }
      closeBusy.current = true;
      const tabIds = pending.filter((tab) => tab.dirty).map((tab) => tab.id);
      if (!tabIds.length) {
        void completeDirtyCloseIntent(intent, closingId);
        return;
      }
      setDirtyCloseFlow({ intent, tabIds, index: 0 });
    },
    [completeDirtyCloseIntent, dirtyCloseFlow, draftSession, privateClose, project],
  );

  const requestCloseProject = useCallback(
    () => beginDirtyCloseFlow('project'),
    [beginDirtyCloseFlow],
  );
  const requestQuitApplication = useCallback(
    () => beginDirtyCloseFlow('quit'),
    [beginDirtyCloseFlow],
  );
  const closeDocumentTab = useCallback(
    (tabId: string) => beginDirtyCloseFlow('tab', tabId),
    [beginDirtyCloseFlow],
  );
  const openProjectAtPath = useCallback(
    (path: string) => beginDirtyCloseFlow({ path }),
    [beginDirtyCloseFlow],
  );

  // Ignore a delayed folder picker if another project was already opened or closed.
  const chooseProjectFolder = useCallback(
    async (createName?: string) => {
      const epoch = transitionEpoch.current;
      try {
        const selected = await open({ directory: true, multiple: false });
        if (epoch !== transitionEpoch.current || !selected || typeof selected !== 'string') return;
        beginDirtyCloseFlow({ path: selected, createName });
      } catch (error) {
        if (epoch === transitionEpoch.current) setLaunchError(String(error));
      }
    },
    [beginDirtyCloseFlow],
  );
  const openProject = useCallback(() => chooseProjectFolder(), [chooseProjectFolder]);
  const createProject = useCallback(
    (name: string) => chooseProjectFolder(name.trim()),
    [chooseProjectFolder],
  );

  const advanceDirtyCloseFlow = useCallback(
    (flow: DirtyCloseFlow) => {
      const nextIndex = flow.index + 1;
      if (nextIndex >= flow.tabIds.length) {
        const changed = latestTabs.current.filter(
          (tab) => tab.dirty && closeDecisions.current.get(tab.id) !== tab.generation,
        );
        if (changed.length) {
          setDirtyCloseFlow({
            intent: flow.intent,
            tabIds: changed.map((tab) => tab.id),
            index: 0,
          });
          return;
        }
        void completeDirtyCloseIntent(flow.intent);
        return;
      }
      setDirtyCloseFlow({ ...flow, index: nextIndex });
    },
    [completeDirtyCloseIntent],
  );

  const cancelDirtyCloseFlow = useCallback(() => {
    transitionEpoch.current++;
    closeBusy.current = false;
    closeDecisions.current.clear();
    setDirtyCloseFlow(null);
  }, []);

  const discardDirtyCloseCurrentDocument = useCallback(() => {
    if (!dirtyCloseFlow || !dirtyCloseCurrentTab || dirtyCloseCurrentTab.saving) return;
    closeDecisions.current.set(dirtyCloseCurrentTab.id, dirtyCloseCurrentTab.generation);
    if (dirtyCloseFlow.intent === 'tab') {
      void completeDirtyCloseIntent('tab', dirtyCloseCurrentTab.id);
      return;
    }
    advanceDirtyCloseFlow(dirtyCloseFlow);
  }, [advanceDirtyCloseFlow, completeDirtyCloseIntent, dirtyCloseCurrentTab, dirtyCloseFlow]);

  const saveDirtyCloseCurrentDocument = useCallback(async () => {
    if (!dirtyCloseFlow || !dirtyCloseCurrentTab) return;

    const epoch = transitionEpoch.current;
    const result = await saveOpenDocumentTab(dirtyCloseCurrentTab, 'close');
    if (result.status !== 'saved' || transitionEpoch.current !== epoch) return;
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
    let disposed = false;
    void import('@tauri-apps/api/window')
      .then(async ({ getCurrentWindow }) => {
        if (disposed) return;
        unlisten = await getCurrentWindow().onCloseRequested((event) => {
          if (allowNativeWindowCloseRef.current) return;
          event.preventDefault();
          requestQuitRef.current();
        });
        if (disposed) unlisten();
        else setCloseFailed(false);
      })
      .catch(() => {
        if (!disposed) setCloseFailed(true);
      });

    return () => {
      disposed = true;
      if (unlisten) unlisten();
    };
  }, [closeAttempt]);

  // Opening a project clears transient feedback, never a failed close listener.
  const safeguards = (
    <StartupNotices closeFailed={closeFailed} retry={() => setCloseAttempt((n) => n + 1)} />
  );
  const rescueDialog = rescuePath && (
    <PendingSaveRescue
      projectPath={rescuePath}
      onDismiss={() => setRescuePath(null)}
      onOpenCopy={(path) => {
        setRescuePath(null);
        openProjectAtPath(path);
      }}
    />
  );

  if (!project) {
    return (
      <AppShell>
        {safeguards}
        <StartFromHomeView
          recentProjects={recentProjects}
          recentProjectsError={recentProjectsError && '__TAURI_INTERNALS__' in window}
          onRetryRecentProjects={() => void loadRecentProjects()}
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
        {rescueDialog}
        <FeedbackCenter error={launchError} />
      </AppShell>
    );
  }

  return (
    <AppShell>
      {safeguards}
      <DraftSessionContext value={draftSession}>
      <WorkspaceView
        key={workspaceGeneration}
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
        closePending={Boolean(dirtyCloseFlow || privateClose) || finishingClose}
        recoveryStatus={recoveryStatus}
        onSaveAllDocuments={saveAllOpenDocuments}
        onCreateStory={createProjectStory}
        onUpdateStoryMetadata={updateProjectStoryMetadata}
        onDeleteStory={deleteProjectStory}
        onCreateChapter={createProjectChapter}
        onRenameChapter={renameProjectChapter}
        onReorderChapters={reorderProjectChapters}
        onPublishSceneChange={publishSceneChange}
        onDeleteDocument={deleteProjectDocument}
        onSaveProjectCalendar={saveProjectCalendar}
        onCreateTimelineEvent={createProjectTimelineEvent}
        onUpdateTimelineEvent={updateProjectTimelineEvent}
        onDeleteTimelineEvent={deleteProjectTimelineEvent}
        onPreviewTimelineEventRemoval={previewProjectTimelineEventRemoval}
        onRefreshTimelineEvents={refreshProjectTimelineEvents}
        onSaveWorldCategories={saveProjectWorldCategories}
        onCreateWorldEntry={createProjectWorldEntry}
        onPreviewWorldEntryDelete={previewWorldEntryDelete}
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
        onImportExportWorkspaceChange={(next: ProjectWorkspace) => {
          if (useAppStore.getState().project === project) setWorkspace(next);
        }}
        onOpenProject={openProject}
        onOpenRecentProject={openProjectAtPath}
        onRemoveRecentProject={removeRecentProjectFromHome}
        onCloseProject={requestCloseProject}
        onQuit={requestQuitApplication}
      />
      </DraftSessionContext>
      {privateClose && (
        <PrivateDraftDialog
          labels={privateClose.labels}
          saving={privateClose.saving}
          onCancel={() => setPrivateClose(null)}
          onDiscard={() => {
            setPrivateClose(null);
            beginDirtyCloseFlow(privateClose.intent, undefined, privateClose.revision);
          }}
        />
      )}
      {rescueDialog}
      {!dirtyCloseFlow && !privateClose && !rescueDialog && recoveryDialog}
      {dirtyCloseFlow && dirtyCloseCurrentTab && (
        <DirtyDocumentCloseDialog
          title={dirtyCloseCurrentTab.title}
          heading={
            dirtyCloseFlow.intent === 'quit'
              ? 'Quit StoryWriter?'
              : dirtyCloseFlow.intent === 'project'
                ? 'Close project?'
                : dirtyCloseFlow.intent === 'tab'
                  ? 'Close document?'
                  : 'Switch projects?'
          }
          progressLabel={
            dirtyCloseFlow.tabIds.length > 1
              ? `Unsaved document ${dirtyCloseFlow.index + 1} of ${dirtyCloseFlow.tabIds.length}`
              : null
          }
          prompt={`Save changes to "${dirtyCloseCurrentTab.title}" before ${dirtyCloseFlow.intent === 'quit' ? 'quitting' : 'closing'}?`}
          saving={dirtyCloseCurrentTab.saving || finishingClose}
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
      {workspace && (
        <SaveBatchRecovery
          key={`batch-${workspaceGeneration}`}
          workspace={workspace}
          tabs={openDocumentTabs}
          openDocument={openProjectDocument}
          openWorld={openProjectWorldEntryDocument}
          refresh={batchRefresh}
          retry={retryBatchTarget}
          summary={
            batchReport.length > 0 && (
              <section aria-label="Save All results" role="status">
                <strong>Save All results</strong>
                <ul>
                  {batchReport.map((result) => (
                    <li key={result.id}>
                      <span>
                        {result.title} — {result.status}
                      </span>
                      {openDocumentTabs.some(
                        (tab) => tab.id === result.id && (tab.dirty || result.reason),
                      ) && (
                        <button
                          className="btn"
                          title={result.id}
                          onClick={() => {
                            const tab = latestTabs.current.find((open) => open.id === result.id);
                            if (tab) focusOpenTab(tab);
                          }}
                        >
                          Review {result.title}
                        </button>
                      )}
                      {result.reason && <div>{result.reason}</div>}
                    </li>
                  ))}
                </ul>
                <button className="btn" onClick={() => setBatchReport([])}>
                  Dismiss results
                </button>
              </section>
            )
          }
        />
      )}
      {(launchError ||
        sessionWarning ||
        sessionError ||
        unavailableTabs.some((row) => !row.loading)) && (
        <div
          className={launchError ? 'feedback-center error' : 'feedback-center'}
          style={{ maxHeight: '38vh', overflow: 'auto' }}
        >
          {launchError && <div role="alert">{launchError}</div>}
          {sessionError && (
            <div role="alert">
              Could not save open tabs. {sessionError}{' '}
              <button className="btn" onClick={() => void persistWorkspaceOpenTabs()}>
                Retry saving tabs
              </button>
            </div>
          )}
          {sessionWarning && (
            <div role="status">
              {sessionWarning}{' '}
              <button className="btn" onClick={() => setSessionWarning(null)}>
                Dismiss notice
              </button>
            </div>
          )}
          {unavailableTabs
            .filter((row) => !row.loading)
            .map((item) => (
              <p key={item.tab.id}>
                Tab unavailable. {item.reason}{' '}
                <button className="btn" onClick={() => void retrySessionTab(item)}>
                  Retry {item.tab.id}
                </button>
              </p>
            ))}
        </div>
      )}
    </AppShell>
  );
}

export default App;
