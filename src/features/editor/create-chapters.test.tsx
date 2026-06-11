/**
 * Tests Create chapters behavior for the editor feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Create Chapters.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { CreateChapterView } from './create-chapters';

/**
 * Covers the behavior where the app collects a chapter title and status before creating.
 */
it('collects a chapter title and status before creating', () => {
  const onCreate = vi.fn();

  render(<CreateChapterView storyId="story-main" onCreate={onCreate} />);

  fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Chapter 2' } });
  fireEvent.change(screen.getByLabelText('Status'), { target: { value: 'Outline' } });
  fireEvent.click(screen.getByRole('button', { name: 'Create chapter' }));

  expect(onCreate).toHaveBeenCalledWith({
    storyId: 'story-main',
    title: 'Chapter 2',
    kind: 'Chapter',
    status: 'Outline',
  });
});
