/**
 * Renders the Edit manuscript text interface for the editor feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { Extension } from '@codemirror/state';
import type { EditorView } from '@codemirror/view';
import { useMemo, useState } from 'react';
import {
  ManuscriptEditor,
  type ManuscriptCursorPosition,
  type ManuscriptScrollTarget,
  type ManuscriptHistoryDepth,
} from '../../shared/components/ManuscriptEditor';
import { formattedMarkdownExtension } from './formatted-markdown-editing.extension';
import { FormattedMarkdownToolbar } from './formatted-markdown-toolbar';

/**
 * Describes the Edit Manuscript Text View Props shape used by the Edit manuscript text
 * workflow.
 */
interface EditManuscriptTextViewProps {
  documentKey?: string | null;
  value: string;
  onChange: (value: string) => void;
  onCursorPositionChange?: (position: ManuscriptCursorPosition) => void;
  scrollTarget?: ManuscriptScrollTarget | null;
  externalValueRevision?: number;
  externalValueAddsToHistory?: boolean;
  historyScopeKey?: string | null;
  undoScopeKey?: string | null;
  extensions?: Extension[];
  toolbarPlacement?: 'inline' | 'none';
  sourceMode?: boolean;
  onSourceModeChange?: (enabled: boolean) => void;
  onEditorViewChange?: (view: EditorView | null) => void;
  onHistoryDepthChange?: (depth: ManuscriptHistoryDepth) => void;
}

/**
 * Renders or coordinates Edit Manuscript Text View for the Edit manuscript text UI flow.
 */
export function EditManuscriptTextView({
  documentKey,
  value,
  onChange,
  onCursorPositionChange,
  scrollTarget,
  externalValueRevision,
  externalValueAddsToHistory,
  historyScopeKey,
  undoScopeKey,
  extensions,
  toolbarPlacement = 'inline',
  sourceMode: controlledSourceMode,
  onSourceModeChange,
  onEditorViewChange,
  onHistoryDepthChange,
}: EditManuscriptTextViewProps) {
  const [editorView, setEditorView] = useState<EditorView | null>(null);
  const [localSourceMode, setLocalSourceMode] = useState(false);
  const sourceMode = controlledSourceMode ?? localSourceMode;
  const setSourceMode = onSourceModeChange ?? setLocalSourceMode;
  const updateEditorView = (view: EditorView | null) => {
    setEditorView(view);
    onEditorViewChange?.(view);
  };
  const editorExtensions = useMemo(
    () => [...(sourceMode ? [] : [formattedMarkdownExtension()]), ...(extensions || [])],
    [extensions, sourceMode],
  );

  return (
    <div className="formatted-markdown-editor">
      {toolbarPlacement !== 'none' && (
        <FormattedMarkdownToolbar
          editorView={editorView}
          sourceMode={sourceMode}
          onSourceModeChange={setSourceMode}
        />
      )}
      <ManuscriptEditor
        documentKey={documentKey}
        ariaLabel="Manuscript editor"
        className="functional-prose-editor cm-prose-editor"
        value={value}
        onChange={onChange}
        onCursorPositionChange={onCursorPositionChange}
        scrollTarget={scrollTarget}
        externalValueRevision={externalValueRevision}
        externalValueAddsToHistory={externalValueAddsToHistory}
        historyScopeKey={historyScopeKey}
        undoScopeKey={undoScopeKey}
        extensions={editorExtensions}
        onEditorViewChange={updateEditorView}
        onHistoryDepthChange={onHistoryDepthChange}
      />
    </div>
  );
}
