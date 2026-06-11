/**
 * Tests Unsaved change indicators behavior for the editor feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Unsaved Change Indicators.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { buildUnsavedChangeIndicator } from './unsaved-change-indicators.store';
import { UnsavedChangeIndicatorView } from './unsaved-change-indicators';

/**
 * Covers the behavior where the app marks an open dirty document with an accessible unsaved status.
 */
it('marks an open dirty document with an accessible unsaved status', () => {
  const indicator = buildUnsavedChangeIndicator({
    documentId: 'chapter-1',
    title: 'Chapter 1',
    dirty: true,
    saving: false,
    wordCount: 42,
  });

  render(<UnsavedChangeIndicatorView indicator={indicator} />);

  expect(screen.getByRole('status', { name: 'Chapter 1 has unsaved changes.' })).toHaveTextContent(
    'Unsaved changes',
  );
  expect(indicator.canSave).toBe(true);
  expect(indicator.tabBadge).toBe('Modified');
});
