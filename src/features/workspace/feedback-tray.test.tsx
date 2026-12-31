/** Preserve unresolved operation failures independently of brief or unrelated status changes. */
import { act, fireEvent, render, renderHook, screen } from '@testing-library/react';
import { afterEach, it, expect, vi } from 'vitest';
import { useWorkspaceFeedback } from './use-workspace-feedback';
import { FeedbackTray } from './feedback-tray';

afterEach(() => {
  vi.useRealTimers();
});
it('keeps failures until dismissal or a successful matching retry', () => {
  vi.useFakeTimers();
  const { result } = renderHook(useWorkspaceFeedback);
  const { notify } = result.current;
  act(() => {
    notify('Check folder', 'x', 'save:a');
    notify('Check folder', 'x', 'save:a');
    notify('Retry backup', 'x', 'backup');
    notify('Saved B', 'check', 'save:b');
  });
  act(() => vi.advanceTimersByTime(30000));
  expect(result.current.items.map((item) => item.message)).toEqual([
    'Check folder',
    'Retry backup',
  ]);
  act(() => notify('Saved A', 'check', 'save:a'));
  render(<FeedbackTray {...result.current} />);
  expect(screen.getByRole('alert')).toHaveTextContent('Retry backup');
  fireEvent.click(screen.getByRole('button', { name: 'Dismiss' }));
  expect(result.current.items.map((item) => item.message)).toEqual(['Saved A']);
});
