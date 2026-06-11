/**
 * Tests Platform neutral title bar behavior for the workspace feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Platform Neutral Title Bar.
 */
import { render } from '@testing-library/react';
import { expect, it } from 'vitest';

import { PlatformNeutralTitleBarSpacer } from './platform-neutral-title-bar';

/**
 * Covers the behavior where the app renders a neutral spacer instead of traffic light controls.
 */
it('renders a neutral spacer instead of traffic light controls', () => {
  const { container } = render(<PlatformNeutralTitleBarSpacer />);

  expect(container.querySelector('.traffic-spacer')).toBeInTheDocument();
  expect(container.querySelectorAll('.traffic .dot')).toHaveLength(0);
});
