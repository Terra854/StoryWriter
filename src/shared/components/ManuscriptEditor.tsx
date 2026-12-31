/**
 * Renders the Manuscript Editor interface for the shared frontend feature. Components here
 * translate props and store state into author-facing controls.
 */
import {
  editorStateCacheKey,
  persistHistorySnapshot,
  persistedHistorySnapshotFor,
} from './editor-state-cache';
import { editorText } from './editor-text';
import { PositionBinding, usePositionOwner, type LiveViewport } from './editor-position-binding';
import { manuscriptSource, manuscriptSourceExtensions, replaceSource } from './manuscript-source';
import { useCallback, useEffect, useRef } from 'react';
import { markdown } from '@codemirror/lang-markdown';
import {
  Compartment,
  EditorSelection,
  EditorState,
  Transaction,
  type Extension,
} from '@codemirror/state';
import { EditorView, keymap } from '@codemirror/view';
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
 * A single long paragraph is one unit of work for the Markdown parser. When it
 * contains only ordinary prose there are no inline nodes to emit. Leave all
 * block parsing and any text with possible markup or line breaks to CommonMark.
 */
const manuscriptMarkdown = markdown({
  extensions: {
    parseInline: [
      {
        name: 'LongPlainParagraph',
        before: 'Escape',
        parse(context, _next, position) {
          if (
            position === context.offset &&
            context.text.length >= 32_768 &&
            !/[\\`&<*_\n\r[\]!~]/.test(context.text)
          ) {
            return context.end;
          }
          return -1;
        },
      },
    ],
  },
});

/**
 * Large dictation and automation inserts can make Chromium build a DOM node for
 * every paragraph before CodeMirror can virtualize them. Use the same selection
 * and source projection as normal typing, but keep this replacement one undo step.
 */
const bulkTextInput = EditorView.domEventHandlers({
  beforeinput(event, view) {
    const { state } = view;
    if (
      event.inputType !== 'insertText' ||
      !event.cancelable ||
      event.isComposing ||
      view.composing ||
      !event.data ||
      event.data.length < 32_768 ||
      state.readOnly ||
      !state.facet(EditorView.editable)
    )
      return false;

    const { from, to } = state.selection.main;
    const text = event.data;
    const insert = () =>
      state.update({
        ...state.replaceSelection(text),
        scrollIntoView: true,
        userEvent: 'input.type',
        annotations: isolateHistory.of('full'),
      });
    if (
      !state.facet(EditorView.inputHandler).some((handler) => handler(view, from, to, text, insert))
    ) {
      view.dispatch(insert());
    }
    return true;
  },
});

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
  /** The navigation scope stays the project path. Undo additionally binds the tab lifetime. */
  undoScopeKey?: string | null;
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
  historyScopeKey,
  undoScopeKey = historyScopeKey,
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
  const documentKeyRef = useRef(editorStateCacheKey(undoScopeKey, documentKey));
  const owner = usePositionOwner(documentKey, value);
  const initialOwner = useRef(owner);
  const positionBinding = useRef<PositionBinding | null>(null);
  const cachedViewport = useRef<LiveViewport | undefined>(undefined);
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
    (doc: string, cacheKey = documentKeyRef.current, identity?: string): EditorState => {
      const snapshot = persistedHistorySnapshotFor(cacheKey, doc);
      const sameVersion = snapshot?.viewport?.identity === identity;
      cachedViewport.current = sameVersion ? snapshot?.viewport : undefined;
      const historyExtensions = snapshot
        ? [history(), historyField.init(() => snapshot.history)]
        : [history()];

      return EditorState.create({
        doc,
        selection: sameVersion ? snapshot?.selection : undefined,
        extensions: [
          ...manuscriptSourceExtensions(doc),
          ...historyExtensions,
          keymap.of([...defaultKeymap, ...historyKeymap]),
          manuscriptMarkdown,
          EditorView.lineWrapping,
          bulkTextInput,
          contentAttributesCompartmentRef.current.of(
            EditorView.contentAttributes.of({ 'aria-label': ariaLabelRef.current }),
          ),
          EditorView.updateListener.of((update) => {
            if (
              update.docChanged ||
              manuscriptSource(update.state) !== manuscriptSource(update.startState)
            ) {
              const nextValue = manuscriptSource(update.state);
              positionBinding.current?.edited();
              if (update.docChanged || nextValue !== valueRef.current) {
                valueRef.current = nextValue;
                onChangeRef.current(nextValue);
              }
              // A line-ending-only revision has an undo step even when CodeMirror's
              // normalized visible text did not change.
              reportHistoryDepth(update.view);
            } else if (update.selectionSet) {
              positionBinding.current?.moved();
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
      // The change listener has already projected a local edit back to its raw value.
      // A matching React echo needs no second full-document conversion or comparison.
      if (valueRef.current === rawValue) return;
      // CodeMirror normalizes existing line endings at construction. Comparing a raw CRLF
      // prop to that document would insert another line break and dirty it on open.
      const nextValue = rawValue.replace(/\r\n?/g, '\n');
      const currentValue = editorText(view.state.doc);
      const change = minimalTextChange(currentValue, nextValue);
      valueRef.current = rawValue;
      view.dispatch({
        changes: {
          from: change.from,
          to: change.to,
          insert: change.insert,
        },
        selection: EditorSelection.cursor(change.from + change.insert.length),
        effects: replaceSource.of(rawValue),
        annotations: [
          Transaction.addToHistory.of(addToHistory),
          ...(addToHistory ? [isolateHistory.of('full')] : []),
        ],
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

    const view = new EditorView({
      parent: hostRef.current,
      state: createEditorState(
        valueRef.current,
        documentKeyRef.current,
        initialOwner.current?.identity,
      ),
    });
    viewRef.current = view;
    if (initialOwner.current) {
      positionBinding.current = new PositionBinding(
        view,
        initialOwner.current,
        cachedViewport.current,
      );
    }
    onEditorViewChangeRef.current?.(view);
    reportCursorPosition(view);
    reportHistoryDepth(view);

    return () => {
      persistHistorySnapshot(documentKeyRef.current, view.state, positionBinding.current?.close());
      positionBinding.current = null;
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

    const nextKey = editorStateCacheKey(undoScopeKey, documentKey);
    if (documentKeyRef.current !== nextKey) {
      // Keep undo and viewport without retaining plugins or closed workspace callbacks.
      persistHistorySnapshot(documentKeyRef.current, view.state, positionBinding.current?.close());
      positionBinding.current = null;
      view.setState(createEditorState(value, nextKey, owner?.identity));
      if (owner) positionBinding.current = new PositionBinding(view, owner, cachedViewport.current);
      documentKeyRef.current = nextKey;
      lastExternalValueRevisionRef.current = externalValueRevision;
      valueRef.current = value;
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
    positionBinding.current?.update(owner);
  }, [
    createEditorState,
    documentKey,
    owner,
    externalValueAddsToHistory,
    externalValueRevision,
    undoScopeKey,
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
    positionBinding.current?.cancelRestore();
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
