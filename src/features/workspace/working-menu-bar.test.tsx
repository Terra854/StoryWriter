/**
 * Tests Working menu bar behavior for the workspace feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Working Menu Bar.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { WorkingMenuBarView } from './working-menu-bar';
import { buildWorkingMenuBarStatus } from './working-menu-bar.store';

/**
 * Covers the behavior where the app shows disabled reasons for commands that are not wired yet.
 */
it('shows disabled reasons for commands that are not wired yet', () => {
  const status = buildWorkingMenuBarStatus({
    projectOpen: true,
    activeDocument: true,
    aiConfigured: false,
    unsavedChanges: false,
  });

  render(<WorkingMenuBarView status={status} />);

  expect(screen.getByLabelText('Working menu bar')).toHaveTextContent('Continue from cursor');
  expect(screen.getByText('Continue from cursor').parentElement).toHaveAttribute(
    'aria-disabled',
    'true',
  );
  expect(
    screen.getByText('Configure and validate a model profile before running AI commands.'),
  ).toBeInTheDocument();
});
