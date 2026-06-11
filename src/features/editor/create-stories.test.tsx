/**
 * Tests Create stories behavior for the editor feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Create Stories.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { CreateStoryView } from './create-stories';

/**
 * Covers the behavior where the app collects story title, type, and status before creating.
 */
it('collects story title, type, and status before creating', () => {
  const onCreate = vi.fn();

  render(<CreateStoryView projectName="Real Project" onCreate={onCreate} />);

  fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Second Arc' } });
  fireEvent.change(screen.getByLabelText('Kind'), { target: { value: 'Novella' } });
  fireEvent.change(screen.getByLabelText('Status'), { target: { value: 'Draft' } });
  fireEvent.click(screen.getByRole('button', { name: 'Create story' }));

  expect(onCreate).toHaveBeenCalledWith({
    name: 'Second Arc',
    kind: 'Novella',
    status: 'Draft',
    timelineAnchor: null,
    logline: '',
  });
});
