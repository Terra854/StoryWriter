/**
 * Covers the Formatted markdown editing workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { render, screen, waitFor } from '@testing-library/react';
import { EditorView } from '@codemirror/view';
import { expect, it } from 'vitest';

import { EditManuscriptTextView } from '../../src/features/editor/edit-manuscript-text';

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
 * Covers the behavior where the app uses the same formatted Markdown editor behavior for story and world-entry
 * documents.
 */
it('uses the same formatted Markdown editor behavior for story and world-entry documents', async () => {
  const story = render(
    <EditManuscriptTextView
      documentKey="story-main:chapter-1"
      value="## Chapter Beat\n\n**Yuzuki** crosses the bridge."
      onChange={() => {}}
    />,
  );
  await waitFor(() => expect(story.container.querySelector('.cm-md-heading-text')).toBeTruthy());
  expect(story.container.querySelector('.cm-md-bold')?.textContent).toBe('Yuzuki');
  expect(editorView(story.container).state.doc.toString()).toContain('**Yuzuki**');
  story.unmount();

  const worldEntry = render(
    <EditManuscriptTextView
      documentKey="world-entry:entry-yuzuki"
      value="## Profile\n\n**Yuzuki Akiyama** is canon."
      onChange={() => {}}
    />,
  );
  await waitFor(() =>
    expect(worldEntry.container.querySelector('.cm-md-heading-text')).toBeTruthy(),
  );
  expect(worldEntry.container.querySelector('.cm-md-bold')?.textContent).toBe('Yuzuki Akiyama');
  expect(screen.getByRole('button', { name: 'Show Markdown source' })).toBeInTheDocument();
  expect(editorView(worldEntry.container).state.doc.toString()).toContain('**Yuzuki Akiyama**');
});
