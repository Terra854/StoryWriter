/** Exercise real CodeMirror history across tab lifetimes and mixed raw line separators. */
import { cleanup, render } from '@testing-library/react';
import { EditorView } from '@codemirror/view';
import { redo, undo, undoDepth } from '@codemirror/commands';
import { afterEach, expect, it, vi } from 'vitest';
import { ManuscriptEditor } from './ManuscriptEditor';
import { manuscriptSource } from './manuscript-source';
import { undoScope } from './editor-state-cache';
import { createOpenDocumentTab } from '../../features/editor/multiple-document-tabs.store';

afterEach(cleanup);

/** Keep the editor mounted when switching owners, just like the desktop shell. */
function view(container: HTMLElement) {
  return EditorView.findFromDOM(container.querySelector('.cm-content')!)!;
}

it.each(['different UUID', 'different root', 'reopen', 'reload'])(
  'isolates private undo after %s',
  (action) => {
    const input = { storyId: 's', documentId: 'd', title: 'Chapter', content: 'Opening' };
    const original = createOpenDocumentTab(input);
    const project = JSON.stringify(['one', '/project']);
    const props = { historyScopeKey: '/project', documentKey: original.id, onChange: vi.fn() };
    const ui = render(
      <ManuscriptEditor
        {...props}
        undoScopeKey={undoScope(project, original)}
        value="Private prior text"
      />,
    );
    const first = view(ui.container);
    first.dispatch({ changes: { from: 0, to: first.state.doc.length, insert: 'Opening' } });
    expect(undoDepth(first.state)).toBe(1);
    const next =
      action === 'reopen'
        ? createOpenDocumentTab(input)
        : action === 'reload'
          ? { ...original, reloadEpoch: 1 }
          : original;
    const scope =
      action === 'different UUID'
        ? JSON.stringify(['two', '/project'])
        : action === 'different root'
          ? JSON.stringify(['one', '/moved'])
          : project;
    ui.rerender(
      <ManuscriptEditor
        key={action}
        {...props}
        undoScopeKey={undoScope(scope, next)}
        value="Opening"
      />,
    );
    const second = view(ui.container);
    expect(undoDepth(second.state)).toBe(0);
    expect(undo(second)).toBe(false);
    expect(manuscriptSource(second.state)).toBe('Opening');
  },
);

/** A separator removed by an edit has to survive both a tab switch and a redo round trip. */
it.each([
  ['A\r\nB\nC\r\n', 3, 4, 'A\r\nBC\r\n'],
  ['A\r\nB', 1, 2, 'AB'],
  ['A\rB\nC', 1, 4, 'AC'],
])('restores the exact original separators in %j', (value, from, to, edited) => {
  const onChange = vi.fn();
  const ui = render(<ManuscriptEditor documentKey="mixed" value={value} onChange={onChange} />);
  view(ui.container).dispatch({ changes: { from, to, insert: '' } });
  expect(onChange).toHaveBeenLastCalledWith(edited);
  ui.rerender(<ManuscriptEditor documentKey="other" value="Other" onChange={onChange} />);
  ui.rerender(<ManuscriptEditor documentKey="mixed" value={edited} onChange={onChange} />);
  const editor = view(ui.container);
  expect(undo(editor)).toBe(true);
  expect(onChange).toHaveBeenLastCalledWith(value);
  expect(redo(editor)).toBe(true);
  expect(onChange).toHaveBeenLastCalledWith(edited);
  expect(undo(editor)).toBe(true);
  expect(manuscriptSource(editor.state)).toBe(value);
});

/** A reviewed replacement may change only raw bytes, with no visible CodeMirror change. */
it('undoes a line-ending-only revision and redoes its exact raw source', () => {
  const onChange = vi.fn();
  const onHistoryDepthChange = vi.fn();
  const props = {
    documentKey: 'separator-only',
    onChange,
    onHistoryDepthChange,
    externalValueAddsToHistory: true,
  };
  const ui = render(<ManuscriptEditor {...props} value={'A\nB'} externalValueRevision={0} />);
  ui.rerender(<ManuscriptEditor {...props} value={'A\r\nB'} externalValueRevision={1} />);
  const editor = view(ui.container);
  expect(manuscriptSource(editor.state)).toBe('A\r\nB');
  expect(onHistoryDepthChange).toHaveBeenLastCalledWith({ undoDepth: 1, redoDepth: 0 });
  expect(undo(editor)).toBe(true);
  expect(onHistoryDepthChange).toHaveBeenLastCalledWith({ undoDepth: 0, redoDepth: 1 });
  expect(onChange).toHaveBeenLastCalledWith('A\nB');
  expect(redo(editor)).toBe(true);
  expect(onChange).toHaveBeenLastCalledWith('A\r\nB');
});
