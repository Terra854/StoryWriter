/**
 * Covers the Platform neutral title bar workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { expect, it } from 'vitest';

import { PlatformNeutralTitleBarSpacer } from '../../src/features/workspace/platform-neutral-title-bar';
import { renderApp } from './renderApp';

/**
 * Covers the behavior where the app keeps traffic light controls out of the title bar contract.
 */
it('keeps traffic light controls out of the title bar contract', () => {
  const { container } = renderApp(<PlatformNeutralTitleBarSpacer />);

  expect(container.querySelector('.traffic-spacer')).toBeInTheDocument();
  expect(container.querySelectorAll('.traffic .dot')).toHaveLength(0);
});
