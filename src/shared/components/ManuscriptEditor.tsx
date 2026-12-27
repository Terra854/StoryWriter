/**
 * Renders the Manuscript Editor interface for the shared frontend feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useCallback, useEffect, useRef } from 'react';
import { markdown } from '@codemirror/lang-markdown';
import {
  Compartment,
  EditorSelection,
  EditorState,
  Transaction,
  type Extension,
} from '@codemirror/state';
import { EditorView, keymap, type ViewUpdate } from '@codemirror/view';
import {
  defaultKeymap,
  history,
  historyField,
  historyKeymap,
  isolateHistory,
  redoDepth,
  undoDepth,
} from '@codemirror/commands';

/**
 * Describes the Manuscript Selection Rect shape used by the Manuscript Editor workflow.
 */
export interface ManuscriptSelectionRect {
  left: number;
  top: number;
  right: number;
  bottom: number;
  width: number;
  height: number;
}

/**
 * Describes the Manuscript Cursor Position shape used by the Manuscript Editor workflow.
 */
export interface ManuscriptCursorPosition {
  line: number;
  column: number;
  offset: number;
  selectionStart: number;
  selectionEnd: number;
  selectedText: string;
  selectionRect: ManuscriptSelectionRect | null;
}

/**
 * Describes the Manuscript History Depth shape used by the Manuscript Editor workflow.
 */
export interface ManuscriptHistoryDepth {
  undoDepth: number;
  redoDepth: number;
}

/**
 * Describes a local scroll or a guarded cross-document passage jump.
 */
export interface ManuscriptScrollTarget {
  position: number;
  revision: number;
  /** The editor may render another chapter during an asynchronous evidence jump. */
  evidence?: {
    documentKey: string;
    historyScopeKey: string;
    quote: string;
    before?: string;
    after?: string;
    onStale: () => void;
  };
}

/** Inputs for the current document and its editor state. */
interface ManuscriptEditorProps {
  documentKey?: string | null;
  value: string;
  onChange: (value: string) => void;
  onCursorPositionChange?: (position: ManuscriptCursorPosition) => void;
  scrollTarget?: ManuscriptScrollTarget | null;
  externalValueRevision?: number;
  externalValueAddsToHistory?: boolean;
  historyScopeKey?: string | null;
  ariaLabel?: string;
  className?: string;
  extensions?: Extension[];
  onEditorViewChange?: (view: EditorView | null) => void;
  onHistoryDepthChange?: (depth: ManuscriptHistoryDepth) => void;
}

/**
 * Stores the NO EXTENSIONS value used by the Manuscript Editor workflow.
 */
const NO_EXTENSIONS: Extension[] = [];
/**
 * Stores the DEFAULT DOCUMENT KEY value used by the Manuscript Editor workflow.
 */
const DEFAULT_DOCUMENT_KEY = '__default__';
/**
 * Stores the DEFAULT HISTORY SCOPE KEY value used by the Manuscript Editor workflow.
 */
const DEFAULT_HISTORY_SCOPE_KEY = '__default__';
/**
 * Stores the MAX PERSISTED HISTORY SNAPSHOTS value used by the Manuscript Editor workflow.
 */
const MAX_PERSISTED_HISTORY_SNAPSHOTS = 64;

/**
 * Describes the Persisted History Snapshot shape used by the Manuscript Editor workflow.
 */
interface PersistedHistorySnapshot {
  doc: string;
  history: unknown;
  selection: EditorSelection;
  lastUsed: number;
}

/**
 * Stores the persisted History Snapshots value used by the Manuscript Editor workflow.
 */
const persistedHistorySnapshots = new Map<string, PersistedHistorySnapshot>();

/**
 * Renders or coordinates Manuscript Editor for the Manuscript Editor UI flow.
 */
export function ManuscriptEditor({
  documentKey,
  value,
  onChange,
  onCursorPositionChange,
  scrollTarget = null,
  externalValueRevision = 0,
  externalValueAddsToHistory = false,
  historyScopeKey = DEFAULT_HISTORY_SCOPE_KEY,
  ariaLabel = 'Manuscript editor',
  className,
  extensions = NO_EXTENSIONS,
  onEditorViewChange,
  onHistoryDepthChange,
}: ManuscriptEditorProps) {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const viewRef = useRef<EditorView | null>(null);
  const contentAttributesCompartmentRef = useRef(new Compartment());
  const externalExtensionsCompartmentRef = useRef(new Compartment());
  const stateCacheRef = useRef(new Map<string, EditorState>());
  const documentKeyRef = useRef(editorStateCacheKey(historyScopeKey, documentKey));
  const onChangeRef = useRef(onChange);
  const onCursorPositionChangeRef = useRef(onCursorPositionChange);
  const onEditorViewChangeRef = useRef(onEditorViewChange);
  const onHistoryDepthChangeRef = useRef(onHistoryDepthChange);
  const ariaLabelRef = useRef(ariaLabel);
  const extensionsRef = useRef(extensions);
  const valueRef = useRef(value);
  const lastExternalValueRevisionRef = useRef(externalValueRevision);
  const lastScrollTargetRevisionRef = useRef(
    scrollTarget?.evidence ? null : (scrollTarget?.revision ?? 0),
  );

  const reportCursorPosition = useCallback((view: EditorView) => {
    const selection = view.state.selection.main;
    const head = selection.head;
    const line = view.state.doc.lineAt(head);
    const from = selection.from;
    const to = selection.to;
    const selectedText = from === to ? '' : view.state.doc.sliceString(from, to);
    onCursorPositionChangeRef.current?.({
      line: line.number,
      column: head - line.from + 1,
      offset: head,
      selectionStart: from,
      selectionEnd: to,
      selectedText,
      selectionRect: selectionRectForView(view, from, to, head),
    });
  }, []);

  const reportHistoryDepth = useCallback((view: EditorView) => {
    onHistoryDepthChangeRef.current?.({
      undoDepth: undoDepth(view.state),
      redoDepth: redoDepth(view.state),
    });
  }, []);

  const createEditorState = useCallback(
    (doc: string, cacheKey = documentKeyRef.current): EditorState => {
      const snapshot = persistedHistorySnapshotFor(cacheKey, doc);
      const historyExtensions = snapshot
        ? [history(), historyField.init(() => snapshot.history)]
        : [history()];

      return EditorState.create({
        doc,
        selection: snapshot?.selection,
        extensions: [
          ...historyExtensions,
          keymap.of([...defaultKeymap, ...historyKeymap]),
          markdown(),
          EditorView.lineWrapping,
          contentAttributesCompartmentRef.current.of(
            EditorView.contentAttributes.of({ 'aria-label': ariaLabelRef.current }),
          ),
          EditorView.updateListener.of((update) => {
            if (update.docChanged) {
              const nextValue = editedSource(valueRef.current, update);
              valueRef.current = nextValue;
              onChangeRef.current(nextValue);
              reportHistoryDepth(update.view);
            }
            if (update.docChanged || update.selectionSet) {
              reportCursorPosition(update.view);
            }
          }),
          externalExtensionsCompartmentRef.current.of(extensionsRef.current),
        ],
      });
    },
    [reportCursorPosition, reportHistoryDepth],
  );

  const updateEditorValueFromProp = useCallback(
    (view: EditorView, rawValue: string, addToHistory = false) => {
      // CodeMirror normalizes existing line endings at construction. Comparing a raw CRLF
      // prop to that document would insert another line break and dirty it on open.
      const nextValue = rawValue.replace(/\r\n?/g, '\n');
      if (view.state.doc.toString() === nextValue) {
        valueRef.current = rawValue;
        return;
      }
      const currentValue = view.state.doc.toString();
      const change = minimalTextChange(currentValue, nextValue);
      valueRef.current = rawValue;
      view.dispatch({
        changes: {
          from: change.from,
          to: change.to,
          insert: change.insert,
        },
        selection: EditorSelection.cursor(change.from + change.insert.length),
        annotations: addToHistory
          ? [Transaction.addToHistory.of(true), isolateHistory.of('full')]
          : Transaction.addToHistory.of(false),
      });
    },
    [],
  );

  const reconfigureActiveView = useCallback((view: EditorView) => {
    view.dispatch({
      effects: [
        contentAttributesCompartmentRef.current.reconfigure(
          EditorView.contentAttributes.of({ 'aria-label': ariaLabelRef.current }),
        ),
        externalExtensionsCompartmentRef.current.reconfigure(extensionsRef.current),
      ],
    });
  }, []);

  useEffect(() => {
    onChangeRef.current = onChange;
  }, [onChange]);

  useEffect(() => {
    onCursorPositionChangeRef.current = onCursorPositionChange;
  }, [onCursorPositionChange]);

  useEffect(() => {
    onEditorViewChangeRef.current = onEditorViewChange;
  }, [onEditorViewChange]);

  useEffect(() => {
    onHistoryDepthChangeRef.current = onHistoryDepthChange;
  }, [onHistoryDepthChange]);

  useEffect(() => {
    if (!hostRef.current) return undefined;
    const stateCache = stateCacheRef.current;

    const view = new EditorView({
      parent: hostRef.current,
      state:
        stateCache.get(documentKeyRef.current) ??
        createEditorState(valueRef.current, documentKeyRef.current),
    });
    viewRef.current = view;
    onEditorViewChangeRef.current?.(view);
    reportCursorPosition(view);
    reportHistoryDepth(view);

    return () => {
      cacheEditorState(stateCache, documentKeyRef.current, view.state);
      view.destroy();
      viewRef.current = null;
      onEditorViewChangeRef.current?.(null);
    };
  }, [createEditorState, reportCursorPosition, reportHistoryDepth]);

  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;

    ariaLabelRef.current = ariaLabel;
    extensionsRef.current = extensions;
    view.dispatch({
      effects: [
        contentAttributesCompartmentRef.current.reconfigure(
          EditorView.contentAttributes.of({ 'aria-label': ariaLabel }),
        ),
        externalExtensionsCompartmentRef.current.reconfigure(extensions),
      ],
    });
  }, [ariaLabel, extensions]);

  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;

    const nextKey = editorStateCacheKey(historyScopeKey, documentKey);
    if (documentKeyRef.current !== nextKey) {
      cacheEditorState(stateCacheRef.current, documentKeyRef.current, view.state);
      const cachedState = stateCacheRef.current.get(nextKey);
      view.setState(cachedState ?? createEditorState(value, nextKey));
      documentKeyRef.current = nextKey;
      lastExternalValueRevisionRef.current = externalValueRevision;
      updateEditorValueFromProp(view, value, false);
      reconfigureActiveView(view);
      onEditorViewChangeRef.current?.(view);
      reportCursorPosition(view);
      reportHistoryDepth(view);
      return;
    }

    const shouldAddToHistory = Boolean(
      externalValueAddsToHistory && externalValueRevision !== lastExternalValueRevisionRef.current,
    );
    lastExternalValueRevisionRef.current = externalValueRevision;
    updateEditorValueFromProp(view, value, shouldAddToHistory);
  }, [
    createEditorState,
    documentKey,
    externalValueAddsToHistory,
    externalValueRevision,
    historyScopeKey,
    reconfigureActiveView,
    reportCursorPosition,
    reportHistoryDepth,
    updateEditorValueFromProp,
    value,
  ]);

  useEffect(() => {
    const view = viewRef.current;
    if (!view || !scrollTarget) return;
    if (scrollTarget.revision === lastScrollTargetRevisionRef.current) return;
    const { evidence, position: rawStart } = scrollTarget;
    if (
      evidence &&
      (documentKey !== evidence.documentKey || historyScopeKey !== evidence.historyScopeKey)
    )
      return;
    lastScrollTargetRevisionRef.current = scrollTarget.revision;
    if (evidence) {
      // Raw file offsets include both halves of CRLF. CodeMirror stores a single line break.
      const prefix = value.slice(0, rawStart);
      const from = prefix.replace(/\r\n?/g, '\n').length;
      const quote = evidence.quote.replace(/\r\n?/g, '\n');
      const to = from + quote.length;
      if (
        !quote ||
        rawStart < 0 ||
        to > view.state.doc.length ||
        !prefix.endsWith(evidence.before ?? '') ||
        !value.slice(rawStart + evidence.quote.length).startsWith(evidence.after ?? '') ||
        view.state.sliceDoc(from, to) !== quote
      ) {
        evidence.onStale();
        return;
      }
      view.dispatch({
        selection: { anchor: from, head: to },
        effects: EditorView.scrollIntoView(from, { y: 'center' }),
      });
      view.focus();
      return;
    }
    const position = Math.min(Math.max(0, scrollTarget.position), view.state.doc.length);
    view.dispatch({
      effects: EditorView.scrollIntoView(position, { y: 'center' }),
    });
  }, [documentKey, historyScopeKey, scrollTarget, value]);

  return <div ref={hostRef} className={className} />;
}

/** Project edits back onto the raw text. CodeMirror counts every line separator as one unit. */
function editedSource(raw: string, update: ViewUpdate): string {
  const next = update.state.doc.toString();
  if (!raw.includes('\r')) return next;
  // An externally supplied replacement already contains the intended separators.
  if (raw.replace(/\r\n?/g, '\n') === next) return raw;
  const separator = raw.match(/\r\n?|\n/)?.[0] ?? '\n';
  let at = 0;
  let position = 0;
  let result = '';
  // Changes arrive in ascending order, so each original code unit is scanned at most once.
  function advance(target: number) {
    while (position < target && at < raw.length) {
      at += raw[at] === '\r' && raw[at + 1] === '\n' ? 2 : 1;
      position += 1;
    }
  }
  update.changes.iterChanges((from, to, _start, _end, inserted) => {
    const previous = at;
    advance(from);
    result += raw.slice(previous, at) + inserted.sliceString(0, inserted.length, separator);
    advance(to);
  });
  return result + raw.slice(at);
}

/**
 * Renders or coordinates editor State Cache Key for the Manuscript Editor UI flow.
 */
function editorStateCacheKey(
  historyScopeKey: string | null | undefined,
  documentKey: string | null | undefined,
) {
  return `${historyScopeKey || DEFAULT_HISTORY_SCOPE_KEY}\u0000${documentKey || DEFAULT_DOCUMENT_KEY}`;
}

/**
 * Renders or coordinates cache Editor State for the Manuscript Editor UI flow.
 */
function cacheEditorState(cache: Map<string, EditorState>, cacheKey: string, state: EditorState) {
  cache.set(cacheKey, state);
  persistHistorySnapshot(cacheKey, state);
}

/**
 * Renders or coordinates persist History Snapshot for the Manuscript Editor UI flow.
 */
function persistHistorySnapshot(cacheKey: string, state: EditorState) {
  const historyState = state.field(historyField, false);
  if (!historyState) return;

  persistedHistorySnapshots.set(cacheKey, {
    doc: state.doc.toString(),
    history: historyState,
    selection: state.selection,
    lastUsed: Date.now(),
  });
  prunePersistedHistorySnapshots();
}

/**
 * Renders or coordinates persisted History Snapshot For for the Manuscript Editor UI flow.
 */
function persistedHistorySnapshotFor(
  cacheKey: string,
  doc: string,
): PersistedHistorySnapshot | null {
  const snapshot = persistedHistorySnapshots.get(cacheKey);
  if (!snapshot || snapshot.doc !== doc) return null;
  snapshot.lastUsed = Date.now();
  return snapshot;
}

/**
 * Renders or coordinates prune Persisted History Snapshots for the Manuscript Editor UI flow.
 */
function prunePersistedHistorySnapshots() {
  if (persistedHistorySnapshots.size <= MAX_PERSISTED_HISTORY_SNAPSHOTS) return;
  const snapshots = [...persistedHistorySnapshots.entries()].sort(
    (left, right) => left[1].lastUsed - right[1].lastUsed,
  );
  for (const [key] of snapshots.slice(
    0,
    persistedHistorySnapshots.size - MAX_PERSISTED_HISTORY_SNAPSHOTS,
  )) {
    persistedHistorySnapshots.delete(key);
  }
}

/**
 * Renders or coordinates minimal Text Change for the Manuscript Editor UI flow.
 */
function minimalTextChange(currentValue: string, nextValue: string) {
  let prefixLength = 0;
  const maxPrefixLength = Math.min(currentValue.length, nextValue.length);
  while (
    prefixLength < maxPrefixLength &&
    currentValue.charCodeAt(prefixLength) === nextValue.charCodeAt(prefixLength)
  ) {
    prefixLength += 1;
  }

  let currentSuffixIndex = currentValue.length;
  let nextSuffixIndex = nextValue.length;
  while (
    currentSuffixIndex > prefixLength &&
    nextSuffixIndex > prefixLength &&
    currentValue.charCodeAt(currentSuffixIndex - 1) === nextValue.charCodeAt(nextSuffixIndex - 1)
  ) {
    currentSuffixIndex -= 1;
    nextSuffixIndex -= 1;
  }

  return {
    from: prefixLength,
    to: currentSuffixIndex,
    insert: nextValue.slice(prefixLength, nextSuffixIndex),
  };
}

/**
 * Renders or coordinates selection Rect For View for the Manuscript Editor UI flow.
 */
function selectionRectForView(
  view: EditorView,
  from: number,
  to: number,
  head: number,
): ManuscriptSelectionRect | null {
  const anchorRect = safeCoordsAtPos(view, from);
  const headRect = safeCoordsAtPos(view, to === from ? head : to);
  const fallbackRect = safeCoordsAtPos(view, head);
  const rects = [anchorRect, headRect, fallbackRect].filter(Boolean) as Array<{
    left: number;
    right: number;
    top: number;
    bottom: number;
  }>;

  if (rects.length === 0) return null;

  const left = Math.min(...rects.map((rect) => rect.left));
  const right = Math.max(...rects.map((rect) => rect.right));
  const top = Math.min(...rects.map((rect) => rect.top));
  const bottom = Math.max(...rects.map((rect) => rect.bottom));

  return {
    left,
    top,
    right,
    bottom,
    width: Math.max(1, right - left),
    height: Math.max(1, bottom - top),
  };
}

/**
 * Renders or coordinates safe Coords At Pos for the Manuscript Editor UI flow.
 */
function safeCoordsAtPos(view: EditorView, position: number) {
  try {
    return view.coordsAtPos(position);
  } catch {
    return null;
  }
}
