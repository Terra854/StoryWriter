/**
 * Covers the Continue recent work workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { ContinueRecentWorkBadge } from '../../src/features/home/continue-recent-work';
import { renderApp } from './renderApp';

/**
 * Covers the behavior where the app renders the active document marker for recent work.
 */
it('renders the active document marker for recent work', () => {
  renderApp(
    <ContinueRecentWorkBadge
      dirty={false}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
    />,
  );

  expect(screen.getByText('Chapter 1')).toBeInTheDocument();
});
