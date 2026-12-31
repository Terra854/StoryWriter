/** Exercise saved and live viewport restoration against real CodeMirror instances. */
import { EditorView } from '@codemirror/view';
import { act, fireEvent, render, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { webcrypto } from 'node:crypto';
import { StrictMode } from 'react';
import { createOpenDocumentTab } from '../../features/editor/multiple-document-tabs.store';
import type { OpenDocumentTab } from '../../features/editor/multiple-document-tabs.types';
import { ManuscriptEditor, type ManuscriptScrollTarget } from './ManuscriptEditor';
import { EditorPositionScope } from './editor-position';
import { saveViewport } from './editor-position-storage';
import { undoScope } from './editor-state-cache';

const root = '/private/One Book';
const text = '🌦\r\nA private sentence.\r\nAnother paragraph.';
const changed = vi.fn();

/** A fresh tab lifetime simulates another app session without reusing process-local history. */
function tab(story = 'book', version = 'saved') {
  return createOpenDocumentTab({
    storyId: story,
    documentId: 'opening',
    title: 'Hidden title',
    content: text,
    diskVersion: version,
  });
}

/** A scoped view uses the same tab lifetime and physical project root as the shell. */
function paper(
  active: OpenDocumentTab,
  options: { root?: string; project?: string; target?: ManuscriptScrollTarget } = {},
) {
  const resolved_root = options.root ?? root;
  const project_id = options.project ?? 'project-uuid';
  const scope = JSON.stringify([project_id, resolved_root]);
  return (
    <EditorPositionScope workspace={{ resolved_root, project_id }} tab={active}>
      <div className="paper-wrap">
        <ManuscriptEditor
          historyScopeKey={resolved_root}
          undoScopeKey={undoScope(scope, active)}
          documentKey={active.id}
          value={active.content}
          onChange={changed}
          scrollTarget={options.target}
        />
      </div>
    </EditorPositionScope>
  );
}

/** Match the desktop shell, whose outer paper container owns the vertical scrollbar. */
function editor() {
  const paper = document.querySelector<HTMLElement>('.paper-wrap')!;
  return { paper, view: EditorView.findFromDOM(paper.querySelector('.cm-content')!)! };
}

/** Simulate editor selection and outer scrolling as independent browser events. */
function move(anchor: number, head: number, top: number) {
  const { view, paper } = editor();
  act(() => view.dispatch({ selection: { anchor, head } }));
  paper.scrollTop = top;
  fireEvent.scroll(paper);
}

beforeEach(() => {
  // JSDOM lacks the secure WebView digest implementation.
  vi.stubGlobal('crypto', webcrypto);
  localStorage.clear();
  changed.mockClear();
});
afterEach(() => vi.unstubAllGlobals());

it('restores a reversed selection and the actual paper scroll on clean reopen without persisting text or paths', async () => {
  const ui = render(paper(tab()));
  move(18, 4, 385);
  fireEvent(window, new window.Event('pagehide'));
  await waitFor(() => expect(localStorage.length).toBe(1));
  const stored = JSON.stringify(localStorage);
  for (const value of ['private sentence', 'Hidden title', root, 'project-uuid', 'book:opening'])
    expect(stored).not.toContain(value);
  ui.unmount();
  render(paper(tab()));
  await waitFor(() =>
    expect(editor().view.state.selection.main).toMatchObject({ anchor: 18, head: 4 }),
  );
  expect(editor().paper.scrollTop).toBe(385);
  expect(changed).not.toHaveBeenCalled();
});

it('keeps independent clean and dirty tab viewports while never writing a dirty selection to the saved version', async () => {
  const saved = tab();
  const other = tab('other');
  const ui = render(paper(saved));
  move(8, 8, 122);
  ui.rerender(paper(other));
  expect(editor().paper.scrollTop).toBe(0);
  move(21, 21, 442);
  ui.rerender(paper(saved));
  expect(editor().view.state.selection.main.head).toBe(8);
  expect(editor().paper.scrollTop).toBe(122);
  const draft = { ...saved, dirty: true, content: text + ' unsaved ending', generation: 1 };
  ui.rerender(paper(draft));
  move(30, 32, 780);
  ui.rerender(paper(other));
  expect(editor().paper.scrollTop).toBe(442);
  ui.rerender(paper(draft));
  expect(editor().view.state.selection.main).toMatchObject({ anchor: 30, head: 32 });
  expect(editor().paper.scrollTop).toBe(780);
  ui.unmount();
  render(paper(tab()));
  await waitFor(() => expect(editor().view.state.selection.main.head).toBe(8));
  expect(editor().paper.scrollTop).toBe(122);
});

it('refuses copied roots, new owners, changed versions, dirty recoveries and missing versions even for identical prose', async () => {
  const ui = render(paper(tab()));
  move(8, 10, 44);
  ui.unmount();
  await waitFor(() => expect(localStorage.length).toBe(1));
  for (const target of [
    paper(tab(), { root: '/private/Copied Book' }),
    paper(tab(), { project: 'different' }),
    paper(tab('different')),
    paper({ ...tab(), storyId: 'mismatched' }),
    paper({ ...tab(), documentId: 'mismatched' }),
    paper(tab('book', 'new version')),
    paper({ ...tab(), dirty: true }),
    paper({ ...tab(), diskVersion: null }),
  ]) {
    const fresh = render(target);
    await act(async () => {
      await new Promise((resolve) => window.setTimeout(resolve, 15));
    });
    expect(editor().view.state.selection.main.head).toBe(0);
    expect(editor().paper.scrollTop).toBe(0);
    fresh.unmount();
  }
  expect(changed).not.toHaveBeenCalled();
});

it('keeps a bounded list across versions and updates existing records in place', () => {
  const point = { anchor: 3, head: 3, length: 10, top: 12 };
  const key = (index: number) => index.toString(16).padStart(64, '0');
  for (let i = 0; i < 130; i++) saveViewport(key(i), point);
  saveViewport(key(2), { ...point, top: 20 });
  const rows = JSON.parse(localStorage.getItem(localStorage.key(0)!)!);
  expect(rows).toHaveLength(128);
  expect(rows[0]).toEqual({ ...point, key: key(2), top: 20 });
  expect(rows[127].key).toBe(key(3));
});

it('gives explicit evidence and immediate user selection priority over stored positions', async () => {
  const ui = render(paper(tab()));
  move(4, 12, 275);
  ui.unmount();
  await waitFor(() => expect(localStorage.length).toBe(1));
  const target = {
    revision: 1,
    position: text.indexOf('Another'),
    evidence: {
      documentKey: 'book:opening',
      historyScopeKey: root,
      quote: 'Another',
      onStale: vi.fn(),
    },
  };
  const jump = render(paper(tab(), { target }));
  await act(async () => {
    await new Promise((resolve) => window.setTimeout(resolve, 25));
  });
  const { view } = editor();
  expect(view.state.sliceDoc(view.state.selection.main.from, view.state.selection.main.to)).toBe(
    'Another',
  );
  expect(target.evidence.onStale).not.toHaveBeenCalled();
  jump.unmount();
  render(paper(tab()));
  move(9, 9, 300);
  await act(async () => {
    await new Promise((resolve) => window.setTimeout(resolve, 25));
  });
  expect(editor().view.state.selection.main.head).toBe(9);
  expect(editor().paper.scrollTop).toBe(300);
  expect(changed).not.toHaveBeenCalled();
});

it('survives the application’s strict-mode effect replay and persists only acknowledged dirty edits', async () => {
  const draft = { ...tab(), content: text + ' extended', dirty: true };
  const ui = render(paper(draft));
  move(31, 31, 476);
  fireEvent(window, new window.Event('pagehide'));
  expect(localStorage.length).toBe(0);
  const saved = { ...draft, dirty: false, savedContent: draft.content, diskVersion: 'next' };
  ui.rerender(paper(saved));
  ui.unmount();
  await waitFor(() => expect(localStorage.length).toBe(1));
  render(<StrictMode>{paper({ ...saved, undoLifetime: 1_000_000 })}</StrictMode>);
  await waitFor(() => expect(editor().view.state.selection.main.head).toBe(31));
  expect(editor().paper.scrollTop).toBe(476);
  expect(changed).not.toHaveBeenCalled();
});

it('rejects malformed or unavailable device preferences without affecting world note edits', async () => {
  const world = () =>
    createOpenDocumentTab({
      kind: 'worldEntry',
      entryId: 'hidden-id',
      title: 'Private place',
      content: text,
      diskVersion: 'world-version',
    });
  const ui = render(paper(world()));
  move(3, 8, 218);
  ui.unmount();
  await waitFor(() => expect(localStorage.length).toBe(1));
  const key = localStorage.key(0)!;
  const [valid] = JSON.parse(localStorage.getItem(key)!);
  // A caret in the middle of an emoji must never become an edit destination.
  localStorage.setItem(key, JSON.stringify([{ ...valid, head: 1 }]));
  const fresh = render(paper(world()));
  await act(async () => {
    await new Promise((resolve) => window.setTimeout(resolve, 25));
  });
  expect(editor().view.state.selection.main.head).toBe(0);
  expect(editor().paper.scrollTop).toBe(0);
  const denied = vi.spyOn(window.Storage.prototype, 'setItem').mockImplementation(() => {
    throw Error('Denied');
  });
  try {
    move(8, 8, 311);
    fireEvent(window, new window.Event('pagehide'));
    expect(editor().view.state.selection.main.head).toBe(8);
    expect(changed).not.toHaveBeenCalled();
    fresh.unmount();
  } finally {
    denied.mockRestore();
  }
});
