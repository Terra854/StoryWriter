/**
 * Owns client-side state transitions for Multiple document tabs. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { OpenDocumentTab, OpenDocumentTabInput } from './multiple-document-tabs.types';
import type { ChapterVersionChange } from './rename-and-reorder-chapters.types';

// The undo cache is process-local. A reopened owner may have identical bytes and IDs.
let nextUndoLifetime = 0;

/**
 * Performs the document Tab Id operation used by the Multiple document tabs workflow.
 */
export function documentTabId(storyId: string, documentId: string): string {
  return `${storyId}:${documentId}`;
}

/**
 * Performs the world Entry Tab Id operation used by the Multiple document tabs workflow.
 */
export function worldEntryTabId(entryId: string): string {
  return `world-entry:${entryId}`;
}

/**
 * Performs the create Open Document Tab operation used by the Multiple document tabs workflow.
 */
export function createOpenDocumentTab(input: OpenDocumentTabInput): OpenDocumentTab {
  const kind = input.kind ?? 'manuscript';
  const storyId = input.storyId ?? null;
  const documentId = input.documentId ?? null;
  const entryId = input.entryId ?? null;
  const id =
    kind === 'worldEntry'
      ? worldEntryTabId(entryId ?? documentId ?? '')
      : documentTabId(storyId ?? '', documentId ?? '');

  return {
    id,
    undoLifetime: ++nextUndoLifetime,
    kind,
    storyId,
    documentId,
    entryId,
    title: input.title,
    content: input.content,
    generation: 0,
    submittedGeneration: null,
    revisionGeneration: 0,
    pendingClose: false,
    entityLinks: input.entityLinks,
    diskVersion: input.diskVersion ?? null,
    metadataVersion: input.metadataVersion,
    factsVersion: input.factsVersion,
    savedTitle: input.title,
    savedContent: input.content,
    wordCount: input.wordCount ?? 0,
    sceneCount: input.sceneCount ?? 0,
    lastSavedAt: input.lastSavedAt ?? null,
    historyUndoDepth: 0,
    savedUndoDepth: 0,
    dirty: false,
    saving: false,
    revisionSource: input.revisionSource ?? null,
    revisionSummary: input.revisionSummary ?? null,
  };
}

/**
 * Performs the upsert Open Document Tab operation used by the Multiple document tabs workflow.
 */
export function upsertOpenDocumentTab(
  tabs: OpenDocumentTab[],
  input: OpenDocumentTabInput,
): OpenDocumentTab[] {
  const next = createOpenDocumentTab(input);
  const index = tabs.findIndex((tab) => tab.id === next.id);
  if (index < 0) return [...tabs, next];

  return tabs.map((tab, i) => (i === index && !tab.dirty ? next : tab));
}

/**
 * Performs the update Open Document Tab operation used by the Multiple document tabs workflow.
 */
export function updateOpenDocumentTab(
  tabs: OpenDocumentTab[],
  tabId: string,
  patch: Partial<
    Pick<
      OpenDocumentTab,
      | 'title'
      | 'content'
      | 'wordCount'
      | 'sceneCount'
      | 'saving'
      | 'revisionSource'
      | 'revisionSummary'
      | 'historyUndoDepth'
    >
  >,
): OpenDocumentTab[] {
  return tabs.map((tab) => {
    if (tab.id !== tabId) return tab;
    const next = { ...tab, ...patch };
    const changed = next.title !== tab.title || next.content !== tab.content;
    // History distinguishes manual retyping. Content guards coalesced edits at equal depth.
    const dirty =
      next.title !== next.savedTitle ||
      next.content !== next.savedContent ||
      next.historyUndoDepth !== next.savedUndoDepth;
    return {
      ...next,
      ...(!dirty && next.recoveryDisk
        ? {
            ...next.recoveryDisk,
            recoveryDisk: undefined,
            mergeAncestor: undefined,
            baselineVersion: undefined,
          }
        : {}),
      generation: tab.generation + (changed ? 1 : 0),
      revisionGeneration: patch.revisionSource ? tab.generation + 1 : tab.revisionGeneration,
      dirty,
    };
  });
}

/** Advance only the baseline verified by the command, preserving later typing and dirty prose. */
export function applyChapterVersionChanges(
  tabs: OpenDocumentTab[],
  submitted: OpenDocumentTab[],
  changes: ChapterVersionChange[],
  rename?: { id: string; title: string },
): OpenDocumentTab[] {
  return tabs.map((tab) => {
    if (tab.kind !== 'manuscript') return tab;
    const original = submitted.find((candidate) => candidate.id === tab.id);
    const change = changes.find(
      (item) => item.story_id === tab.storyId && item.document_id === tab.documentId,
    );
    if (
      !change ||
      !change.disk_version ||
      change.previous !== tab.diskVersion ||
      change.previous !== original?.diskVersion
    )
      return tab;
    if (rename?.id !== tab.id) return { ...tab, diskVersion: change.disk_version };

    // A title entered after the rename started is still unsaved, even at equal undo depth.
    const title = tab.title === original.title ? rename.title : tab.title;
    return {
      ...tab,
      title,
      generation: tab.generation + (title === tab.title ? 0 : 1),
      savedTitle: rename.title,
      diskVersion: change.disk_version,
      dirty:
        title !== rename.title ||
        tab.content !== tab.savedContent ||
        tab.historyUndoDepth !== tab.savedUndoDepth,
    };
  });
}

/** Apply a synchronous local rename when no intervening editor activity is possible. */
export function renameOpenDocumentTabPersisted(
  tabs: OpenDocumentTab[],
  tabId: string,
  title: string,
  diskVersion?: string | null,
): OpenDocumentTab[] {
  return tabs.map((tab) => {
    if (tab.id !== tabId) return tab;
    const textDirty =
      tab.content !== tab.savedContent || tab.historyUndoDepth !== tab.savedUndoDepth;
    return {
      ...tab,
      title,
      savedTitle: title,
      generation: tab.generation + 1,
      diskVersion: diskVersion ?? tab.diskVersion,
      dirty: textDirty,
    };
  });
}

/**
 * Performs the mark Open Document Tab Saved operation used by the Multiple document tabs
 * workflow.
 */
export function markOpenDocumentTabSaved(
  tabs: OpenDocumentTab[],
  saved: OpenDocumentTabInput,
  submitted?: OpenDocumentTab,
): OpenDocumentTab[] {
  const savedTab = createOpenDocumentTab(saved);
  return tabs.map((tab) => {
    if (tab.id !== savedTab.id) return tab;
    const snapshot = submitted ?? tab;
    if (
      snapshot.id !== tab.id ||
      (tab.submittedGeneration !== null && tab.submittedGeneration !== snapshot.generation)
    )
      return tab;
    const newer =
      snapshot.generation !== tab.generation ||
      snapshot.content !== tab.content ||
      snapshot.title !== tab.title ||
      snapshot.historyUndoDepth !== tab.historyUndoDepth;
    const current = newer
      ? tab
      : {
          ...tab,
          title: savedTab.title,
          content: savedTab.content,
          wordCount: savedTab.wordCount,
          sceneCount: savedTab.sceneCount,
        };
    const dirty =
      current.content !== savedTab.content ||
      current.title !== savedTab.title ||
      current.historyUndoDepth !== snapshot.historyUndoDepth;
    return {
      ...current,
      saving: false,
      pendingClose: false,
      submittedGeneration: null,
      savedContent: savedTab.content,
      savedTitle: savedTab.title,
      savedUndoDepth: snapshot.historyUndoDepth,
      lastSavedAt: savedTab.lastSavedAt,
      entityLinks: saved.entityLinks ?? tab.entityLinks,
      diskVersion: savedTab.diskVersion,
      baselineVersion: undefined,
      mergeAncestor: undefined,
      recoveryDisk: undefined,
      metadataVersion: savedTab.metadataVersion,
      factsVersion: savedTab.factsVersion,
      dirty,
      revisionSource:
        dirty && current.revisionGeneration > snapshot.generation ? current.revisionSource : null,
      revisionSummary:
        dirty && current.revisionGeneration > snapshot.generation ? current.revisionSummary : null,
    };
  });
}

/**
 * Performs the open Document Tab Persistence Input operation used by the Multiple document
 * tabs workflow.
 */
export function openDocumentTabPersistenceInput(tab: OpenDocumentTab): OpenDocumentTabInput {
  return {
    kind: tab.kind,
    storyId: tab.storyId,
    documentId: tab.documentId,
    entryId: tab.entryId,
    title: tab.title,
    content: tab.content,
    wordCount: tab.wordCount,
    sceneCount: tab.sceneCount,
    lastSavedAt: tab.lastSavedAt,
    diskVersion: tab.diskVersion,
    metadataVersion: tab.metadataVersion,
    factsVersion: tab.factsVersion,
    revisionSource: tab.revisionSource,
    revisionSummary: tab.revisionSummary,
  };
}

/**
 * Performs the close Open Document Tab operation used by the Multiple document tabs workflow.
 */
export function closeOpenDocumentTab(
  tabs: OpenDocumentTab[],
  tabId: string,
): { tabs: OpenDocumentTab[]; nextActiveTabId: string | null } {
  const index = tabs.findIndex((tab) => tab.id === tabId);
  if (index < 0) return { tabs, nextActiveTabId: tabs[0]?.id ?? null };

  const remaining = tabs.filter((tab) => tab.id !== tabId);
  const nextActiveTabId = remaining[Math.min(index, remaining.length - 1)]?.id ?? null;
  return { tabs: remaining, nextActiveTabId };
}

/**
 * Performs the close Open Document Tab Keeping Active operation used by the Multiple document
 * tabs workflow.
 */
export function closeOpenDocumentTabKeepingActive(
  tabs: OpenDocumentTab[],
  tabId: string,
  activeTabId: string | null,
): { tabs: OpenDocumentTab[]; nextActiveTabId: string | null } {
  const closed = closeOpenDocumentTab(tabs, tabId);
  if (activeTabId && activeTabId !== tabId && closed.tabs.some((tab) => tab.id === activeTabId)) {
    return { tabs: closed.tabs, nextActiveTabId: activeTabId };
  }

  return closed;
}

/**
 * Performs the adjacent Open Document Tab Id operation used by the Multiple document tabs
 * workflow.
 */
export function adjacentOpenDocumentTabId(
  tabs: OpenDocumentTab[],
  activeTabId: string | null,
  direction: 1 | -1,
): string | null {
  if (tabs.length < 2 || !activeTabId) return null;
  const index = tabs.findIndex((tab) => tab.id === activeTabId);
  if (index < 0) return tabs[0]?.id ?? null;
  return tabs[(index + direction + tabs.length) % tabs.length]?.id ?? null;
}

/** A metadata save or restore is independent of any in-flight text save.
 * Move only the saved baseline if newer typing, attribution or a pending close owns this tab.
 */
export function acknowledgeWorldMemory(
  tab: OpenDocumentTab,
  saved: OpenDocumentTabInput,
  expectedVersion: string | null,
): OpenDocumentTab {
  if (
    tab.kind !== 'worldEntry' ||
    tab.entryId !== saved.entryId ||
    tab.diskVersion !== expectedVersion
  )
    return tab;
  const next = createOpenDocumentTab(saved);
  const retain = tab.dirty || tab.saving || tab.pendingClose;
  if (!retain) {
    const accepted = markOpenDocumentTabSaved([tab], saved, tab)[0];
    // A complete revision can replace the document outside CodeMirror. Keep pin and
    // fact-only changes on the current stack, but never map old undo through new prose.
    return tab.content === next.content
      ? accepted
      : {
          ...accepted,
          reloadEpoch: (tab.reloadEpoch ?? 0) + 1,
          historyUndoDepth: 0,
          savedUndoDepth: 0,
        };
  }
  return {
    ...tab,
    savedTitle: next.title,
    savedContent: next.content,
    diskVersion: next.diskVersion,
    baselineVersion: undefined,
    mergeAncestor: undefined,
    recoveryDisk: undefined,
    metadataVersion: next.metadataVersion,
    factsVersion: next.factsVersion,
    dirty: tab.dirty || tab.title !== next.title || tab.content !== next.content,
  };
}
