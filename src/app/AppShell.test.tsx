/**
 * Tests App Shell behavior for the application shell feature. The cases describe the expected
 * contract for future changes to preserve.
 */
import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { AppShell } from './AppShell';

/**
 * Groups the shell pass-through tests so future layout changes keep rendering supplied content.
 */
describe('AppShell', () => {
  /**
   * Covers the behavior where the shell renders the accepted UI surface passed through it.
   */
  it('renders the accepted UI surface passed through it', () => {
    render(
      <AppShell>
        <main>StoryWriter surface</main>
      </AppShell>,
    );

    expect(screen.getByText('StoryWriter surface')).toBeInTheDocument();
  });
});
