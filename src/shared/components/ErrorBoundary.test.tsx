/** Exercise the actual React root callbacks without leaking exception content. */
import { act, screen } from '@testing-library/react';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vitest';
import { ErrorBoundary } from './ErrorBoundary';

/** Simulate a component whose error accidentally includes private document data. */
function FailedDocument(): never {
  throw new Error('PRIVATE_CHAPTER /private/project PRIVATE_API_KEY');
}

it('shows recovery guidance and reports only the stable code on a render failure', () => {
  const error = vi.spyOn(console, 'error').mockImplementation(() => undefined);
  const container = document.body.appendChild(document.createElement('div'));
  const root = createRoot(container, ErrorBoundary.rootHandlers);
  try {
    act(() => {
      root.render(
        <ErrorBoundary>
          <FailedDocument />
        </ErrorBoundary>,
      );
    });
    expect(screen.getByRole('alert')).toHaveTextContent('Check for recovered drafts');
    expect(container.textContent).not.toMatch(/PRIVATE_|\/private/);
    expect(error.mock.calls).toEqual([['StoryWriter renderer error SW-UI-001']]);
  } finally {
    act(() => root.unmount());
    container.remove();
    error.mockRestore();
  }
});
