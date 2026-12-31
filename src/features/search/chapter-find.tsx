/** Keyboard-first, literal search in the live chapter without a replacement or persistence path. */
import { useLayoutEffect, useRef, useState } from 'react';
import { SearchQuery } from '@codemirror/search';
import { EditorView } from '@codemirror/view';
import './chapter-find.css';

/** Keep queries local to this mounted chapter. Enter visits the next match, Shift+Enter the previous. */
export function ChapterFind({
  view,
  request,
  onClose,
}: {
  view: EditorView;
  request: number;
  onClose: () => void;
}) {
  const input = useRef<globalThis.HTMLInputElement>(null);
  const [message, setMessage] = useState('');
  useLayoutEffect(() => {
    input.current?.focus();
    input.current?.select();
  }, [request]);
  const move = (back: boolean) => {
    if (!input.current?.value || !view.dom.isConnected) return;
    const { state } = view;
    const { from, to } = state.selection.main;
    const search = new SearchQuery({ search: input.current.value, literal: true });
    // Traversing compact CodeMirror text avoids allocating all matches or flattening large chapters.
    const select = (start: number, end: number) => {
      const cursor = search.getCursor(state, start, end);
      let found;
      for (let result = cursor.next(); !result.done; result = cursor.next()) {
        found = result.value;
        if (!back) break;
      }
      if (!found) return false;
      view.dispatch({
        selection: { anchor: found.from, head: found.to },
        effects: EditorView.scrollIntoView(found.from, { y: 'center' }),
      });
      return true;
    };
    const exact =
      from < to && state.sliceDoc(from, to).toLowerCase() === input.current.value.toLowerCase();
    const matched = back
      ? select(0, exact ? from : to)
      : select(exact ? to : from, state.doc.length);
    setMessage(
      matched ? '' : select(0, state.doc.length) ? 'Wrapped around' : 'No match in chapter',
    );
    input.current.focus();
  };
  return (
    <div
      className="chapter-find"
      role="search"
      aria-label="Chapter"
      onKeyDown={(e) => {
        if (e.nativeEvent.isComposing) return;
        if (e.key === 'Escape') {
          e.preventDefault();
          onClose();
        } else if (e.key === 'Enter' && e.target === input.current) {
          e.preventDefault();
          move(e.shiftKey);
        }
      }}
    >
      <input
        ref={input}
        aria-label="Find in chapter"
        placeholder="Find in chapter"
        onChange={() => setMessage('')}
      />
      <button type="button" className="btn-ghost" onClick={() => move(true)}>
        Previous
      </button>
      <button type="button" className="btn-ghost" onClick={() => move(false)}>
        Next
      </button>
      <button
        type="button"
        className="btn-ghost"
        aria-label="Close chapter search"
        onClick={onClose}
      >
        ×
      </button>
      {message && <span role="status">{message}</span>}
    </div>
  );
}
