/**
 * Tests Manuscript Editor behavior for the shared frontend feature. The cases describe the
 * expected contract for future changes to preserve.
 */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { undo, redo } from '@codemirror/commands';
import { EditorSelection, EditorState, Transaction } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { useState } from 'react';
import { expect, it, vi } from 'vitest';

import { inlineEntityLinksExtension } from '../../features/context/inline-entity-links.extension';
import { inlineSuggestionReviewExtension } from '../../features/ai/inline-suggestion-review.extension';
import {
  applyInlineSuggestion,
  resolveInlineSuggestionForContent,
} from '../../features/ai/selection-ai-actions.store';
import type { SelectionAiSuggestion } from '../../features/ai/selection-ai-actions.types';
import { ManuscriptEditor } from './ManuscriptEditor';

/**
 * Renders or coordinates Editor Harness for the Manuscript Editor UI flow.
 */
function EditorHarness() {
  const [activeKey, setActiveKey] = useState<'chapter-1' | 'chapter-2'>('chapter-1');
  const [values, setValues] = useState({
    'chapter-1': 'Chapter one',
    'chapter-2': 'Chapter two',
  });

  return (
    <div>
      <button type="button" onClick={() => setActiveKey('chapter-1')}>
        Chapter 1
      </button>
      <button type="button" onClick={() => setActiveKey('chapter-2')}>
        Chapter 2
      </button>
      <ManuscriptEditor
        documentKey={activeKey}
        value={values[activeKey]}
        onChange={(value) => setValues((current) => ({ ...current, [activeKey]: value }))}
      />
    </div>
  );
}

/**
 * Renders or coordinates External History Harness for the Manuscript Editor UI flow.
 */
function ExternalHistoryHarness() {
  const [value, setValue] = useState('Alpha beta gamma');
  const [revision, setRevision] = useState(0);

  return (
    <div>
      <button
        type="button"
        onClick={() => {
          setValue('Alpha better gamma');
          setRevision((current) => current + 1);
        }}
      >
        Accept AI edit
      </button>
      <ManuscriptEditor
        documentKey="chapter-1"
        value={value}
        externalValueRevision={revision}
        externalValueAddsToHistory
        onChange={setValue}
      />
    </div>
  );
}

/**
 * Stores the first Suggestion value used by the Manuscript Editor workflow.
 */
const firstSuggestion: SelectionAiSuggestion = {
  id: 'continuity_issue_1',
  workflow: 'assistant_chat',
  title: 'Continuity edit staged',
  explanation: 'Fix beta.',
  rangeStart: 6,
  rangeEnd: 10,
  originalText: 'beta',
  replacementText: 'better',
  hunks: [
    {
      id: 'continuity_issue_1_hunk_1',
      rangeStart: 6,
      rangeEnd: 10,
      originalText: 'beta',
      replacementText: 'better',
      status: 'pending',
    },
  ],
};

/**
 * Stores the second Suggestion value used by the Manuscript Editor workflow.
 */
const secondSuggestion: SelectionAiSuggestion = {
  id: 'assistant_edit_2',
  workflow: 'assistant_chat',
  title: 'Assistant edit staged',
  explanation: 'Fix gamma.',
  rangeStart: 11,
  rangeEnd: 16,
  originalText: 'gamma',
  replacementText: 'delta',
  hunks: [
    {
      id: 'assistant_edit_2_hunk_1',
      rangeStart: 11,
      rangeEnd: 16,
      originalText: 'gamma',
      replacementText: 'delta',
      status: 'pending',
    },
  ],
};

/**
 * Stores the multi Hunk Suggestion value used by the Manuscript Editor workflow.
 */
const multiHunkSuggestion: SelectionAiSuggestion = {
  id: 'continuity_all',
  workflow: 'assistant_chat',
  title: 'Continuity edits staged',
  explanation: 'Fix beta and gamma.',
  rangeStart: 6,
  rangeEnd: 16,
  originalText: 'beta\n\ngamma',
  replacementText: 'better\n\ndelta',
  hunks: [
    {
      id: 'continuity_all_hunk_1',
      rangeStart: 6,
      rangeEnd: 10,
      originalText: 'beta',
      replacementText: 'better',
      status: 'pending',
    },
    {
      id: 'continuity_all_hunk_2',
      rangeStart: 11,
      rangeEnd: 16,
      originalText: 'gamma',
      replacementText: 'delta',
      status: 'pending',
    },
  ],
};

/**
 * Renders or coordinates Inline Suggestion Harness for the Manuscript Editor UI flow.
 */
function InlineSuggestionHarness() {
  const [suggestion, setSuggestion] = useState<SelectionAiSuggestion | null>(firstSuggestion);

  return (
    <div>
      <button type="button" onClick={() => setSuggestion(secondSuggestion)}>
        Stage second diff
      </button>
      <button type="button" onClick={() => setSuggestion(null)}>
        Clear diff
      </button>
      <ManuscriptEditor
        documentKey="chapter-1"
        value="Alpha beta gamma"
        onChange={() => {}}
        extensions={inlineSuggestionReviewExtension(suggestion, {
          onAccept: () => {},
          onReject: () => {},
        })}
      />
    </div>
  );
}

/**
 * Renders or coordinates Inline Entity Link Open Harness for the Manuscript Editor UI flow.
 */
function InlineEntityLinkOpenHarness() {
  const [activeKey, setActiveKey] = useState<'chapter-entity-link' | 'entry-yuzuki' | null>(
    'chapter-entity-link',
  );
  const [values, setValues] = useState({
    'chapter-entity-link': 'Yuzuki entered the theatre.',
    'entry-yuzuki': 'Yuzuki profile.',
  });
  const entries = [
    {
      id: 'entry_yuzuki',
      project_id: 'project-1',
      category_id: 'cat_character',
      name: 'Yuzuki',
      aliases: [],
      status: 'draft',
      summary: '',
      notes_path: 'world/entries/entry_yuzuki.md',
      pinned: false,
    },
  ];

  const openEntry = () => {
    setActiveKey(null);
    window.setTimeout(() => setActiveKey('entry-yuzuki'), 0);
  };

  return (
    <div>
      <button type="button" onClick={() => setActiveKey('chapter-entity-link')}>
        Back to chapter
      </button>
      {activeKey ? (
        <ManuscriptEditor
          documentKey={activeKey}
          historyScopeKey="inline-entity-link-open-test"
          value={values[activeKey]}
          onChange={(value) => setValues((current) => ({ ...current, [activeKey]: value }))}
          extensions={
            activeKey === 'chapter-entity-link'
              ? inlineEntityLinksExtension(entries, 'chapter-entity-link', openEntry)
              : []
          }
        />
      ) : (
        <div>Loading entry</div>
      )}
    </div>
  );
}

/**
 * Renders or coordinates editor View for the Manuscript Editor UI flow.
 */
function editorView(container: HTMLElement) {
  const editor = container.querySelector('.cm-editor');
  if (!(editor instanceof HTMLElement)) {
    throw new Error('CodeMirror editor was not mounted');
  }
  const found = EditorView.findFromDOM(editor);
  if (!found) {
    throw new Error('CodeMirror view was not available');
  }
  return found;
}

/**
 * Covers the behavior where the app keeps undo and redo history per document when switching tabs.
 */
it('keeps undo and redo history per document when switching tabs', () => {
  const { container } = render(<EditorHarness />);
  const view = () => editorView(container);

  act(() => {
    view().dispatch({
      changes: { from: 'Chapter one'.length, insert: ' revised' },
      annotations: Transaction.userEvent.of('input.type'),
    });
  });
  expect(view().state.doc.toString()).toBe('Chapter one revised');

  fireEvent.click(screen.getByRole('button', { name: 'Chapter 2' }));
  act(() => {
    view().dispatch({
      changes: { from: 'Chapter two'.length, insert: ' edited' },
      annotations: Transaction.userEvent.of('input.type'),
    });
  });
  expect(view().state.doc.toString()).toBe('Chapter two edited');

  fireEvent.click(screen.getByRole('button', { name: 'Chapter 1' }));
  expect(view().state.doc.toString()).toBe('Chapter one revised');
  act(() => {
    expect(undo(view())).toBe(true);
  });
  expect(view().state.doc.toString()).toBe('Chapter one');

  fireEvent.click(screen.getByRole('button', { name: 'Chapter 2' }));
  expect(view().state.doc.toString()).toBe('Chapter two edited');

  fireEvent.click(screen.getByRole('button', { name: 'Chapter 1' }));
  act(() => {
    expect(redo(view())).toBe(true);
  });
  expect(view().state.doc.toString()).toBe('Chapter one revised');
});

/**
 * Covers the behavior where the app reports undo history depth so dirty state can follow the save point.
 */
it('reports undo history depth so dirty state can follow the save point', () => {
  const onHistoryDepthChange = vi.fn();
  const { container } = render(
    <ManuscriptEditor
      documentKey="chapter-1"
      value="Saved text"
      onChange={() => {}}
      onHistoryDepthChange={onHistoryDepthChange}
    />,
  );
  const view = () => editorView(container);

  expect(onHistoryDepthChange).toHaveBeenLastCalledWith({ undoDepth: 0, redoDepth: 0 });

  act(() => {
    view().dispatch({
      changes: { from: 0, to: 'Saved text'.length, insert: 'Changed text' },
      annotations: Transaction.userEvent.of('input.type'),
    });
  });
  expect(onHistoryDepthChange).toHaveBeenLastCalledWith({ undoDepth: 1, redoDepth: 0 });

  act(() => {
    expect(undo(view())).toBe(true);
  });
  expect(view().state.doc.toString()).toBe('Saved text');
  expect(onHistoryDepthChange).toHaveBeenLastCalledWith({ undoDepth: 0, redoDepth: 1 });
});

/**
 * Covers the behavior where the app keeps AI edit accept, undo, and redo from selecting the whole document.
 */
it('keeps AI edit accept, undo, and redo from selecting the whole document', () => {
  const { container } = render(<ExternalHistoryHarness />);
  const view = () => editorView(container);
  const betaStart = 'Alpha '.length;
  const betaEnd = betaStart + 'beta'.length;

  act(() => {
    view().dispatch({
      selection: EditorSelection.range(betaStart, betaEnd),
    });
  });

  fireEvent.click(screen.getByRole('button', { name: 'Accept AI edit' }));
  expect(view().state.doc.toString()).toBe('Alpha better gamma');
  expect(view().state.selection.main.empty).toBe(true);

  act(() => {
    expect(undo(view())).toBe(true);
  });
  expect(view().state.doc.toString()).toBe('Alpha beta gamma');
  expect(selectionIsWholeDocument(view())).toBe(false);

  act(() => {
    expect(redo(view())).toBe(true);
  });
  expect(view().state.doc.toString()).toBe('Alpha better gamma');
  expect(selectionIsWholeDocument(view())).toBe(false);
});

/**
 * Covers the behavior where the app replaces the active inline diff instead of stacking staged suggestions.
 */
it('replaces the active inline diff instead of stacking staged suggestions', () => {
  const { container } = render(<InlineSuggestionHarness />);

  expect(container.querySelectorAll('.cm-ai-diff-widget')).toHaveLength(1);
  expect(container.querySelector('.cm-ai-diff-widget')?.textContent).toContain('better');

  fireEvent.click(screen.getByRole('button', { name: 'Stage second diff' }));

  expect(container.querySelectorAll('.cm-ai-diff-widget')).toHaveLength(1);
  expect(container.querySelector('.cm-ai-diff-widget')?.textContent).not.toContain('better');
  expect(container.querySelector('.cm-ai-diff-widget')?.textContent).toContain('delta');

  fireEvent.click(screen.getByRole('button', { name: 'Clear diff' }));

  expect(container.querySelectorAll('.cm-ai-diff-widget')).toHaveLength(0);
});

/**
 * Covers the behavior where the app renders and applies multiple non-overlapping inline diff hunks as one staged
 * suggestion.
 */
it('renders and applies multiple non-overlapping inline diff hunks as one staged suggestion', () => {
  const { container } = render(
    <ManuscriptEditor
      documentKey="chapter-1"
      value="Alpha beta gamma"
      onChange={() => {}}
      extensions={inlineSuggestionReviewExtension(multiHunkSuggestion, {
        onAccept: () => {},
        onReject: () => {},
      })}
    />,
  );

  expect(container.querySelectorAll('.cm-ai-diff-widget')).toHaveLength(2);
  expect(container.querySelectorAll('.cm-ai-diff-widget')[0]?.textContent).toContain('better');
  expect(container.querySelectorAll('.cm-ai-diff-widget')[1]?.textContent).toContain('delta');

  const resolved = resolveInlineSuggestionForContent('Alpha beta gamma', multiHunkSuggestion);
  expect(resolved).not.toBeNull();
  expect(applyInlineSuggestion('Alpha beta gamma', resolved!)).toBe('Alpha better delta');
});

/**
 * Covers the behavior where the app keeps manuscript undo history when an inline entity click remounts the editor.
 */
it('keeps manuscript undo history when an inline entity click remounts the editor', async () => {
  const { container } = render(<InlineEntityLinkOpenHarness />);
  const view = () => editorView(container);

  act(() => {
    view().dispatch({
      changes: { from: 'Yuzuki entered'.length, insert: ' quietly' },
      annotations: Transaction.userEvent.of('input.type'),
    });
  });
  expect(view().state.doc.toString()).toBe('Yuzuki entered quietly the theatre.');

  const entityLink = container.querySelector('.cm-entity-link');
  expect(entityLink).toBeInstanceOf(HTMLElement);
  fireEvent.click(entityLink as HTMLElement);

  await waitFor(() => {
    expect(view().state.doc.toString()).toBe('Yuzuki profile.');
  });

  fireEvent.click(screen.getByRole('button', { name: 'Back to chapter' }));
  await waitFor(() => {
    expect(view().state.doc.toString()).toBe('Yuzuki entered quietly the theatre.');
  });

  act(() => {
    expect(undo(view())).toBe(true);
  });
  expect(view().state.doc.toString()).toBe('Yuzuki entered the theatre.');
});

/**
 * Renders or coordinates selection Is Whole Document for the Manuscript Editor UI flow.
 */
function selectionIsWholeDocument(view: EditorView): boolean {
  const selection = view.state.selection.main;
  return selection.from === 0 && selection.to === view.state.doc.length;
}

/** The pending jump must wait for the right story even when both tabs have the same text. */
it('selects exact UTF-16 evidence only after its target tab renders and rejects changed quotes', () => {
  const value = '😀İ e\u0301 quartz compass';
  const stale = vi.fn();
  const onChange = vi.fn();
  const target = {
    revision: 2,
    position: value.indexOf('quartz'),
    evidence: {
      documentKey: 'B:opening',
      historyScopeKey: 'project',
      quote: 'quartz',
      onStale: stale,
    },
  };
  const props = { historyScopeKey: 'project', value, onChange };
  const { rerender } = render(<ManuscriptEditor documentKey="A:opening" {...props} />);
  rerender(<ManuscriptEditor documentKey="A:opening" {...props} scrollTarget={target} />);
  const view = EditorView.findFromDOM(document.querySelector('.cm-content')!)!;
  expect(view.state.selection.main.empty).toBe(true);
  rerender(<ManuscriptEditor documentKey="B:opening" {...props} scrollTarget={target} />);
  expect(view.state.selection.main.from).toBe(target.position);
  expect(view.state.selection.main.to).toBe(target.position + 6);
  expect(view.hasFocus).toBe(true);
  rerender(
    <ManuscriptEditor
      documentKey="B:opening"
      {...props}
      scrollTarget={{ ...target, revision: 3, position: 0 }}
    />,
  );
  expect(stale).toHaveBeenCalledOnce();
  expect(view.state.selection.main.from).toBe(target.position);
  expect(onChange).not.toHaveBeenCalled();
});

/** CodeMirror counts a CRLF as one position. Rust and the raw document count two. */
it('projects CRLF evidence to editor lines and rejects a repeated phrase with changed neighbors', () => {
  const stale = vi.fn();
  const raw = '😀\r\nleft quartz right';
  const props = {
    documentKey: 'A:opening',
    historyScopeKey: 'project',
    value: raw,
    onChange: vi.fn(),
  };
  const target = {
    position: raw.indexOf('quartz'),
    revision: 1,
    evidence: {
      documentKey: 'A:opening',
      historyScopeKey: 'project',
      quote: 'quartz',
      before: 'left ',
      after: ' right',
      onStale: stale,
    },
  };
  const { rerender } = render(<ManuscriptEditor {...props} scrollTarget={target} />);
  const view = EditorView.findFromDOM(document.querySelector('.cm-content')!)!;
  const selection = view.state.selection.main;
  expect(view.state.sliceDoc(selection.from, selection.to)).toBe('quartz');
  expect(view.state.doc.toString()).toBe(raw.replace('\r\n', '\n'));
  expect(props.onChange).not.toHaveBeenCalled();
  rerender(
    <ManuscriptEditor
      {...props}
      value={raw.replace('left', 'lost')}
      scrollTarget={{ ...target, revision: 2 }}
    />,
  );
  expect(stale).toHaveBeenCalledOnce();
});

/** The editor normalizes positions but must retain the author's separators and trailing spaces. */
it('keeps mixed line endings around a Unicode edit and uses the original convention for new lines', () => {
  const onChange = vi.fn();
  const value = 'A😀\r\nB  \nC\r\n';
  render(<ManuscriptEditor documentKey="line-endings" value={value} onChange={onChange} />);
  const view = EditorView.findFromDOM(document.querySelector('.cm-content')!)!;
  view.dispatch({ changes: { from: 3, insert: '!\nMore' } });
  expect(onChange).toHaveBeenLastCalledWith('A😀!\r\nMore\r\nB  \nC\r\n');
});

/** A transaction can contain several changes in the original coordinate space. */
it('preserves untouched separators on multi-range edits, undo, redo and identical paste', () => {
  const onChange = vi.fn();
  const prefix = 'İ😀\r\n'.repeat(2000);
  const value = prefix + 'left\nright\rEnd';
  render(<ManuscriptEditor documentKey="multiple-crlf" value={value} onChange={onChange} />);
  const view = EditorView.findFromDOM(document.querySelector('.cm-content')!)!;
  const end = view.state.doc.length;
  view.dispatch({
    changes: [
      { from: end - 9, insert: 'A\n' },
      { from: end, insert: '😀' },
    ],
  });
  const edited = prefix + 'left\nA\r\nright\rEnd😀';
  expect(onChange).toHaveBeenLastCalledWith(edited);
  expect(undo(view)).toBe(true);
  expect(onChange).toHaveBeenLastCalledWith(value);
  expect(redo(view)).toBe(true);
  expect(onChange).toHaveBeenLastCalledWith(edited);
  const doc = view.state.doc;
  view.dispatch({ changes: { from: 0, to: doc.length, insert: doc.toString() } });
  expect(onChange).toHaveBeenLastCalledWith(edited);
});

/** Synthetic beforeinput does not perform a browser edit. Only the bulk handler can
 * change the buffer, so these checks distinguish a safe fallback from a double write. */
it('preserves source separators and respects native composition during large input', () => {
  const onChange = vi.fn();
  const { container } = render(
    <ManuscriptEditor documentKey="bulk" value={'Before\r\nAfter'} onChange={onChange} />,
  );
  const view = editorView(container);
  act(() => view.dispatch({ selection: EditorSelection.single(7, 12) }));
  const data = 'A lantern 🌊\n'.repeat(3500);
  const send = (options: ConstructorParameters<typeof window.InputEvent>[1]) =>
    fireEvent(
      view.contentDOM,
      new window.InputEvent('beforeinput', {
        inputType: 'insertText',
        bubbles: true,
        cancelable: true,
        data,
        ...options,
      }),
    );
  send({ isComposing: true });
  send({ cancelable: false });
  send({ data: 'small' });
  send({ inputType: 'insertCompositionText' });
  expect(onChange).not.toHaveBeenCalled();
  expect(send({})).toBe(false);
  expect(onChange).toHaveBeenCalledExactlyOnceWith('Before\r\n' + data.replace(/\n/g, '\r\n'));
  act(() => {
    undo(view);
  });
  expect(onChange).toHaveBeenLastCalledWith('Before\r\nAfter');
  expect(view.state.selection.main.from).toBe(7);
  expect(view.state.selection.main.to).toBe(12);
});

/** A text event from a platform input service cannot bypass a locked review editor. */
it('does not dispatch a bulk insert into a read-only editor', () => {
  const onChange = vi.fn();
  const { container } = render(
    <ManuscriptEditor
      documentKey="locked"
      value="Keep"
      onChange={onChange}
      extensions={[EditorState.readOnly.of(true)]}
    />,
  );
  const view = editorView(container);
  fireEvent(
    view.contentDOM,
    new window.InputEvent('beforeinput', {
      inputType: 'insertText',
      bubbles: true,
      cancelable: true,
      data: 'a'.repeat(40000),
    }),
  );
  expect(onChange).not.toHaveBeenCalled();
  expect(view.state.doc.toString()).toBe('Keep');
});
