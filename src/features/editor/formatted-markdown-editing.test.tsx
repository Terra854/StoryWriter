/**
 * Tests Formatted markdown editing behavior for the editor feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Formatted Markdown Editing.
 */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { deleteCharBackward, redo, undo } from '@codemirror/commands';
import { EditorSelection, Transaction } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { readFileSync } from 'node:fs';
import { useState } from 'react';
import { expect, it, vi } from 'vitest';

import { EditManuscriptTextView } from './edit-manuscript-text';
import { FormattedMarkdownToolbar } from './formatted-markdown-toolbar';

/**
 * Renders or coordinates editor View for the Formatted markdown editing UI flow.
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
 * Covers the behavior where the app renders common Markdown as formatted prose decorations by default.
 */
it('renders common Markdown as formatted prose decorations by default', async () => {
  const { container } = render(
    <EditManuscriptTextView
      documentKey="chapter-1"
      value={'### Scene One\n\n**Yuzuki** meets *Aiko*.\n\n- First beat\n\n> Quoted line\n\n---'}
      onChange={() => {}}
    />,
  );

  await waitFor(() => expect(container.querySelector('.cm-md-heading-text')).toBeTruthy());

  expect(container.querySelector('.cm-md-heading-text')?.textContent).toContain('Scene One');
  expect(container.querySelector('.cm-md-bold')?.textContent).toBe('Yuzuki');
  expect(container.querySelector('.cm-md-italic')?.textContent).toBe('Aiko');
  expect(container.querySelector('.cm-md-list-marker')?.textContent).toBe('•');
  expect(container.querySelector('.cm-md-quote-line')).toBeTruthy();
  expect(container.querySelector('.cm-md-scene-break')).toBeTruthy();
  expect(editorView(container).state.doc.toString()).toContain('### Scene One');
});

/** Keep the fence state aligned with scene navigation after edits and undo. */
it('requires a matching fence marker and run length before formatting prose again', () => {
  const source = '  ~~~~js\n**inside**\n~~~\n---\n~~~~ words\n~~~~~\n**after**\n---';
  const { container } = render(
    <EditManuscriptTextView documentKey="fence" value={source} onChange={() => {}} />,
  );
  const view = editorView(container);
  expect(container.querySelectorAll('.cm-md-scene-break')).toHaveLength(1);
  expect(container.querySelector('.cm-md-bold')?.textContent).toBe('after');
  act(() => view.dispatch({ changes: { from: 2, insert: '~~' } }));
  expect(container.querySelector('.cm-md-bold')).toBeNull();
  expect(container.querySelector('.cm-md-scene-break')).toBeNull();
  act(() => {
    expect(undo(view)).toBe(true);
  });
  expect(container.querySelector('.cm-md-bold')?.textContent).toBe('after');
});

/**
 * Covers the behavior where the app can toggle back to Markdown source rendering.
 */
it('can toggle back to Markdown source rendering', async () => {
  const { container } = render(
    <EditManuscriptTextView documentKey="chapter-1" value="### Scene One" onChange={() => {}} />,
  );

  await waitFor(() => expect(container.querySelector('.cm-md-hidden-marker')).toBeTruthy());

  fireEvent.click(screen.getByRole('button', { name: 'Show Markdown source' }));

  await waitFor(() => expect(container.querySelector('.cm-md-hidden-marker')).toBeNull());
});

/**
 * Covers the behavior where the app keeps incomplete heading markers visible while typing in formatted mode.
 */
it('keeps incomplete heading markers visible while typing in formatted mode', async () => {
  const { container } = render(
    <EditManuscriptTextView documentKey="chapter-1" value={'## '} onChange={() => {}} />,
  );

  await waitFor(() => expect(editorView(container)).toBeTruthy());

  expect(container.querySelector('.cm-md-hidden-marker')).toBeNull();
  expect(container.querySelector('.cm-content')?.textContent).toContain('##');
});

/**
 * Covers the behavior where the app applies formatting commands as canonical Markdown and preserves undo.
 */
it('applies formatting commands as canonical Markdown and preserves undo', async () => {
  const onChange = vi.fn();
  const { container } = render(
    <EditManuscriptTextView documentKey="chapter-1" value="Plain text" onChange={onChange} />,
  );
  const view = () => editorView(container);

  await waitFor(() => expect(screen.getByRole('button', { name: 'Bold' })).not.toBeDisabled());

  act(() => {
    view().dispatch({
      selection: EditorSelection.range(0, 5),
    });
  });
  fireEvent.click(screen.getByRole('button', { name: 'Bold' }));

  expect(view().state.doc.toString()).toBe('**Plain** text');
  expect(onChange).toHaveBeenLastCalledWith('**Plain** text');

  act(() => {
    expect(undo(view())).toBe(true);
  });
  expect(view().state.doc.toString()).toBe('Plain text');
});

/**
 * Covers the behavior where the app keeps the external formatting toolbar wired after switching documents.
 */
it('keeps the external formatting toolbar wired after switching documents', async () => {
  function ExternalToolbarHarness() {
    const [documentKey, setDocumentKey] = useState('chapter-1');
    const [value, setValue] = useState('First text');
    const [editorView, setEditorView] = useState<EditorView | null>(null);
    const [sourceMode, setSourceMode] = useState(false);

    return (
      <>
        <button
          type="button"
          onClick={() => {
            setDocumentKey('chapter-2');
            setValue('Second text');
          }}
        >
          Switch document
        </button>
        <FormattedMarkdownToolbar
          editorView={editorView}
          sourceMode={sourceMode}
          onSourceModeChange={setSourceMode}
        />
        <EditManuscriptTextView
          documentKey={documentKey}
          value={value}
          onChange={setValue}
          toolbarPlacement="none"
          sourceMode={sourceMode}
          onSourceModeChange={setSourceMode}
          onEditorViewChange={setEditorView}
        />
      </>
    );
  }

  const { container } = render(<ExternalToolbarHarness />);
  const view = () => editorView(container);

  await waitFor(() => expect(screen.getByRole('button', { name: 'Bold' })).not.toBeDisabled());

  fireEvent.click(screen.getByRole('button', { name: 'Switch document' }));

  await waitFor(() => expect(view().state.doc.toString()).toBe('Second text'));
  await waitFor(() => expect(screen.getByRole('button', { name: 'Bold' })).not.toBeDisabled());

  act(() => {
    view().dispatch({ selection: EditorSelection.range(0, 6) });
  });
  fireEvent.click(screen.getByRole('button', { name: 'Bold' }));

  expect(view().state.doc.toString()).toBe('**Second** text');
});

/**
 * Covers the behavior where the app supports heading levels and additional Markdown block commands.
 */
it('supports heading levels and additional Markdown block commands', async () => {
  const { container } = render(
    <EditManuscriptTextView
      documentKey="chapter-1"
      value={'Scene title\n\nfirst beat\nsecond beat'}
      onChange={() => {}}
    />,
  );
  const view = () => editorView(container);

  await waitFor(() => expect(screen.getByRole('button', { name: 'Heading 1' })).not.toBeDisabled());

  fireEvent.click(screen.getByRole('button', { name: 'Heading 1' }));
  expect(view().state.doc.toString()).toBe('# Scene title\n\nfirst beat\nsecond beat');

  act(() => {
    view().dispatch({ selection: EditorSelection.range(15, view().state.doc.length) });
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ordered list' }));
  expect(view().state.doc.toString()).toContain('1. first beat\n2. second beat');

  act(() => {
    view().dispatch({ selection: EditorSelection.range(15, view().state.doc.length) });
  });
  fireEvent.click(screen.getByRole('button', { name: 'Task list' }));
  expect(view().state.doc.toString()).toContain('- [ ] first beat\n- [ ] second beat');
});

/**
 * Covers the behavior where the app styles each formatted Markdown heading level distinctly.
 */
it('styles each formatted Markdown heading level distinctly', () => {
  const css = readFileSync('src/app/theme.css', 'utf8');
  const headingRules = [3, 4, 5, 6].map((level) => {
    const match = css.match(
      new RegExp(`\\.functional-prose-editor \\.cm-md-heading-text-${level}\\s*\\{[^}]+\\}`),
    );
    expect(match?.[0], `missing H${level} style`).toBeTruthy();
    return match?.[0] ?? '';
  });

  expect(css).not.toContain(
    '.functional-prose-editor .cm-md-heading-text-3,\n.functional-prose-editor .cm-md-heading-text-4',
  );
  expect(new Set(headingRules).size).toBe(4);
});

/**
 * Covers the behavior where the app supports inline code, strikethrough, and fenced code block commands.
 */
it('supports inline code, strikethrough, and fenced code block commands', async () => {
  const { container } = render(
    <EditManuscriptTextView documentKey="chapter-1" value="format me" onChange={() => {}} />,
  );
  const view = () => editorView(container);

  await waitFor(() =>
    expect(screen.getByRole('button', { name: 'Inline code' })).not.toBeDisabled(),
  );

  act(() => {
    view().dispatch({ selection: EditorSelection.range(0, 6) });
  });
  fireEvent.click(screen.getByRole('button', { name: 'Inline code' }));
  expect(view().state.doc.toString()).toBe('`format` me');

  act(() => {
    view().dispatch({ selection: EditorSelection.range(9, 11) });
  });
  fireEvent.click(screen.getByRole('button', { name: 'Strikethrough' }));
  expect(view().state.doc.toString()).toBe('`format` ~~me~~');

  act(() => {
    view().dispatch({ selection: EditorSelection.range(0, view().state.doc.length) });
  });
  fireEvent.click(screen.getByRole('button', { name: 'Code block' }));
  expect(view().state.doc.toString()).toBe('```\n`format` ~~me~~\n```');
});

/**
 * Covers the behavior where the app cleans up hidden Markdown scaffolding when formatted text is deleted.
 */
it('cleans up hidden Markdown scaffolding when formatted text is deleted', async () => {
  const onChange = vi.fn();
  const { container } = render(
    <EditManuscriptTextView
      documentKey="chapter-1"
      value="### **vampire child**"
      onChange={onChange}
    />,
  );
  const view = () => editorView(container);

  await waitFor(() => expect(container.querySelector('.cm-md-heading-text')).toBeTruthy());

  act(() => {
    view().dispatch({
      changes: { from: 6, to: 19 },
      annotations: Transaction.userEvent.of('delete.selection'),
    });
  });

  expect(view().state.doc.toString()).toBe('');
  expect(onChange).toHaveBeenLastCalledWith('');
  expect(container.querySelector('.cm-content')?.textContent).not.toContain('#');
});

/**
 * Covers the behavior where the app keeps formatting stable across undo and redo after scaffold cleanup.
 */
it('keeps formatting stable across undo and redo after scaffold cleanup', async () => {
  const { container } = render(
    <EditManuscriptTextView
      documentKey="chapter-1"
      value="### **vampire child**"
      onChange={() => {}}
    />,
  );
  const view = () => editorView(container);

  await waitFor(() => expect(container.querySelector('.cm-md-bold')).toBeTruthy());

  act(() => {
    view().dispatch({
      changes: { from: 6, to: 19 },
      annotations: Transaction.userEvent.of('delete.selection'),
    });
  });
  expect(view().state.doc.toString()).toBe('');

  act(() => {
    expect(undo(view())).toBe(true);
  });
  expect(view().state.doc.toString()).toBe('### **vampire child**');
  await waitFor(() =>
    expect(container.querySelector('.cm-md-bold')?.textContent).toBe('vampire child'),
  );

  act(() => {
    expect(redo(view())).toBe(true);
  });
  expect(view().state.doc.toString()).toBe('');
  expect(container.querySelector('.cm-content')?.textContent).not.toContain('#');
});

/**
 * Covers the behavior where the app removes empty inline formatting markers without exposing raw Markdown.
 */
it('removes empty inline formatting markers without exposing raw Markdown', async () => {
  const onChange = vi.fn();
  const { container } = render(
    <EditManuscriptTextView
      documentKey="chapter-1"
      value="The **bell** rang."
      onChange={onChange}
    />,
  );
  const view = () => editorView(container);

  await waitFor(() => expect(container.querySelector('.cm-md-bold')).toBeTruthy());

  act(() => {
    view().dispatch({
      changes: { from: 6, to: 10 },
      annotations: Transaction.userEvent.of('delete.selection'),
    });
  });

  expect(view().state.doc.toString()).toBe('The  rang.');
  expect(onChange).toHaveBeenLastCalledWith('The  rang.');
  expect(container.querySelector('.cm-content')?.textContent).not.toContain('****');
});

/**
 * Covers the behavior where the app backspaces normally inside bold text without moving the cursor through hidden
 * markers.
 */
it('backspaces normally inside bold text without moving the cursor through hidden markers', async () => {
  const { container } = render(
    <EditManuscriptTextView
      documentKey="chapter-1"
      value="The **bell** rang."
      onChange={() => {}}
    />,
  );
  const view = () => editorView(container);

  await waitFor(() => expect(container.querySelector('.cm-md-bold')).toBeTruthy());

  act(() => {
    view().dispatch({ selection: EditorSelection.cursor(10) });
    expect(deleteCharBackward(view())).toBe(true);
  });

  expect(view().state.doc.toString()).toBe('The **bel** rang.');
  expect(view().state.selection.main.head).toBe(9);
  expect(container.querySelector('.cm-md-bold')?.textContent).toBe('bel');
});
