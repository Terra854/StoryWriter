/**
 * Tests Continue recent work behavior for the home feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app home and project entry frontend behavior for Continue Recent Work.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { ContinueRecentWorkBadge } from './continue-recent-work';

/**
 * Covers the behavior where the app shows the active document returned by continue recent work.
 */
it('shows the active document returned by continue recent work', () => {
  render(
    <ContinueRecentWorkBadge
      dirty
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Draft',
        word_count: 1,
        scene_count: 0,
        last_saved_at: null,
      }}
    />,
  );

  expect(screen.getByText('Chapter 1 *')).toBeInTheDocument();
});
