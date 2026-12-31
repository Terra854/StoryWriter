/** Retain recent closed undo snapshots independently of the live editor tabs. */
import { useEffect } from 'react';
import { historyField } from '@codemirror/commands';
import type { EditorState, EditorSelection } from '@codemirror/state';
import { manuscriptSource } from './manuscript-source';
import type { LiveViewport } from './editor-position-binding';

const maxClosed = 12;
const maxSourceUnits = 2_000_000;

/** Map insertion order is recency order. A large live manuscript can never evict another live tab. */
export function pruneHistory<T extends { doc: string }>(
  snapshots: Map<string, T>,
  live: ReadonlySet<string>,
) {
  let units = 0,
    count = 0;
  for (const [key, snapshot] of Array.from(snapshots).reverse()) {
    if (live.has(key)) continue;
    if (count >= maxClosed || units + snapshot.doc.length > maxSourceUnits) {
      snapshots.delete(key);
      continue;
    }
    units += snapshot.doc.length;
    count++;
  }
}

/**
 * Stores the DEFAULT DOCUMENT KEY value used by the Manuscript Editor workflow.
 */
const DEFAULT_DOCUMENT_KEY = '__default__';
/**
 * Stores the DEFAULT HISTORY SCOPE KEY value used by the Manuscript Editor workflow.
 */
const DEFAULT_HISTORY_SCOPE_KEY = '__default__';

/**
 * Describes the Persisted History Snapshot shape used by the Manuscript Editor workflow.
 */
interface PersistedHistorySnapshot {
  doc: string;
  history: unknown;
  selection: EditorSelection;
  viewport?: LiveViewport;
}

/**
 * Stores the persisted History Snapshots value used by the Manuscript Editor workflow.
 */
const persistedHistorySnapshots = new Map<string, PersistedHistorySnapshot>();
const liveHistoryKeys = new Set<string>();

/** The single desktop workspace owns its open tabs even when a panel remounts the editor.
 * Defer pruning across effect cleanup so a render cannot briefly evict live undo. */
export function useOpenEditorHistory(scope: string, tabs: readonly HistoryOwner[]) {
  useEffect(() => {
    const keys = tabs.map((tab) => editorStateCacheKey(undoScope(scope, tab), tab.id));
    keys.forEach((key) => liveHistoryKeys.add(key));
    pruneHistory(persistedHistorySnapshots, liveHistoryKeys);
    return () => {
      keys.forEach((key) => liveHistoryKeys.delete(key));
      window.queueMicrotask(() => pruneHistory(persistedHistorySnapshots, liveHistoryKeys));
    };
  }, [scope, tabs]);
}

/** A close/reopen or explicit reload supersedes every previous stack for that document. */
interface HistoryOwner {
  id: string;
  undoLifetime?: number;
  reloadEpoch?: number;
}

/** The document key is appended by the editor. The project scope includes UUID and physical root. */
export function undoScope(projectScope: string, tab?: HistoryOwner | null) {
  return JSON.stringify([projectScope, tab?.undoLifetime ?? 0, tab?.reloadEpoch ?? 0]);
}

/**
 * Renders or coordinates editor State Cache Key for the Manuscript Editor UI flow.
 */
export function editorStateCacheKey(
  historyScopeKey: string | null | undefined,
  documentKey: string | null | undefined,
) {
  return `${historyScopeKey || DEFAULT_HISTORY_SCOPE_KEY}\u0000${documentKey || DEFAULT_DOCUMENT_KEY}`;
}

/** Keep the most recent snapshot last so eviction does not depend on timestamp resolution. */
export function persistHistorySnapshot(
  cacheKey: string,
  state: EditorState,
  viewport?: LiveViewport,
) {
  const historyState = state.field(historyField, false);
  if (!historyState) return;

  persistedHistorySnapshots.delete(cacheKey);
  persistedHistorySnapshots.set(cacheKey, {
    doc: manuscriptSource(state),
    history: historyState,
    selection: state.selection,
    viewport,
  });
  window.queueMicrotask(() => pruneHistory(persistedHistorySnapshots, liveHistoryKeys));
}

/**
 * Renders or coordinates persisted History Snapshot For for the Manuscript Editor UI flow.
 */
export function persistedHistorySnapshotFor(
  cacheKey: string,
  doc: string,
): PersistedHistorySnapshot | null {
  const snapshot = persistedHistorySnapshots.get(cacheKey);
  if (!snapshot) return null;
  persistedHistorySnapshots.delete(cacheKey);
  if (snapshot.doc !== doc) return null;
  return snapshot;
}
