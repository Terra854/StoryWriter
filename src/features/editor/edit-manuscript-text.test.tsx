/**
 * Tests Edit manuscript text behavior for the editor feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Edit Manuscript Text.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { EditManuscriptTextView } from './edit-manuscript-text';

vi.mock('../../shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({
    value,
    onChange,
    ariaLabel,
  }: {
    value: string;
    onChange: (value: string) => void;
    ariaLabel: string;
  }) => (
    <textarea
      aria-label={ariaLabel}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

/**
 * Covers the behavior where the app renders an editable manuscript surface and emits text changes.
 */
it('renders an editable manuscript surface and emits text changes', () => {
  const onChange = vi.fn();

  render(<EditManuscriptTextView value="Initial text" onChange={onChange} />);

  fireEvent.change(screen.getByLabelText('Manuscript editor'), {
    target: { value: 'Initial text with a new sentence.' },
  });

  expect(onChange).toHaveBeenCalledWith('Initial text with a new sentence.');
});
