/**
 * Covers the Create a project workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { CreateProjectDialog } from '../../src/features/home/create-a-project';
import { renderApp } from './renderApp';

/**
 * Covers the behavior where the app opens a real create-project dialog instead of the old sample story modal.
 */
it('opens a real create-project dialog instead of the old sample story modal', () => {
  const onCreate = vi.fn();

  renderApp(<CreateProjectDialog open onClose={() => undefined} onCreate={onCreate} />);
  fireEvent.change(screen.getByLabelText(/project name/i), {
    target: { value: 'Real Project' },
  });
  fireEvent.click(screen.getByRole('button', { name: /create project/i }));

  expect(onCreate).toHaveBeenCalledWith('Real Project');
  expect(screen.queryByText('The Ash Kingdoms')).not.toBeInTheDocument();
});
