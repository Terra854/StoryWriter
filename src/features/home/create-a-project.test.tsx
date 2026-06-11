/**
 * Tests Create a project behavior for the home feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app home and project entry frontend behavior for Create A Project.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { CreateProjectDialog } from './create-a-project';

/**
 * Covers the behavior where the app collects a project name before creating a local project.
 */
it('collects a project name before creating a local project', () => {
  const onCreate = vi.fn();

  render(<CreateProjectDialog open onClose={() => undefined} onCreate={onCreate} />);

  const createButton = screen.getByRole('button', { name: /create project/i });
  expect(createButton).toBeDisabled();

  fireEvent.change(screen.getByLabelText(/project name/i), {
    target: { value: 'New Draft' },
  });
  expect(createButton).toBeEnabled();

  fireEvent.click(createButton);
  expect(onCreate).toHaveBeenCalledWith('New Draft');
});
