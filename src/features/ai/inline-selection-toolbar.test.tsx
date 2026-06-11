/**
 * Tests Inline selection toolbar behavior for the ai feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Inline Selection Toolbar.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { InlineSelectionToolbar } from './inline-selection-toolbar';

/**
 * Stores the selection value used by the Inline selection toolbar workflow.
 */
const selection = {
  line: 1,
  column: 4,
  offset: 4,
  selectionStart: 0,
  selectionEnd: 4,
  selectedText: 'Lyra',
  selectionRect: {
    left: 100,
    top: 120,
    right: 140,
    bottom: 144,
    width: 40,
    height: 24,
  },
};

/**
 * Covers the behavior where the app renders selected text actions and dispatches toolbar commands.
 */
it('renders selected text actions and dispatches toolbar commands', () => {
  const onAsk = vi.fn();
  const onRewrite = vi.fn();
  const onExpand = vi.fn();
  const onCondense = vi.fn();

  render(
    <InlineSelectionToolbar
      selection={selection}
      onAsk={onAsk}
      onRewrite={onRewrite}
      onExpand={onExpand}
      onCondense={onCondense}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));
  fireEvent.click(screen.getByRole('button', { name: 'Rewrite' }));
  fireEvent.click(screen.getByRole('button', { name: 'Expand' }));
  fireEvent.click(screen.getByRole('button', { name: 'Condense' }));

  expect(onAsk).toHaveBeenCalledTimes(1);
  expect(onRewrite).toHaveBeenCalledTimes(1);
  expect(onExpand).toHaveBeenCalledTimes(1);
  expect(onCondense).toHaveBeenCalledTimes(1);
});

/**
 * Covers the behavior where the app does not render without selected text.
 */
it('does not render without selected text', () => {
  render(
    <InlineSelectionToolbar
      selection={{ ...selection, selectedText: '', selectionStart: 4, selectionEnd: 4 }}
      onAsk={vi.fn()}
      onRewrite={vi.fn()}
      onExpand={vi.fn()}
      onCondense={vi.fn()}
    />,
  );

  expect(screen.queryByRole('toolbar', { name: 'Selected text AI actions' })).toBeNull();
});
