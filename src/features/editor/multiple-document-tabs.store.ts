/**
 * Owns client-side state transitions for Multiple document tabs. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { OpenDocumentTab, OpenDocumentTabInput } from './multiple-document-tabs.types';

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
    kind,
    storyId,
    documentId,
    entryId,
    title: input.title,
    content: input.content,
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
    const hasContentPatch = Object.prototype.hasOwnProperty.call(patch, 'content');
    const hasHistoryPatch = Object.prototype.hasOwnProperty.call(patch, 'historyUndoDepth');
    const next = { ...tab, ...patch };
    const textDirty = hasHistoryPatch
      ? next.historyUndoDepth !== next.savedUndoDepth
      : tab.dirty || (hasContentPatch && next.content !== tab.content);
    return {
      ...next,
      dirty: next.title !== next.savedTitle || textDirty,
    };
  });
}

/**
 * Performs the rename Open Document Tab Persisted operation used by the Multiple document tabs
 * workflow.
 */
export function renameOpenDocumentTabPersisted(
  tabs: OpenDocumentTab[],
  tabId: string,
  title: string,
): OpenDocumentTab[] {
  return tabs.map((tab) => {
    if (tab.id !== tabId) return tab;
    const textDirty = tab.historyUndoDepth !== tab.savedUndoDepth;
    return {
      ...tab,
      title,
      savedTitle: title,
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
): OpenDocumentTab[] {
  const savedTab = createOpenDocumentTab(saved);
  return tabs.map((tab) => {
    if (tab.id !== savedTab.id) return tab;
    const currentUndoDepth = tab.historyUndoDepth;
    return {
      ...savedTab,
      historyUndoDepth: currentUndoDepth,
      savedUndoDepth: currentUndoDepth,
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
