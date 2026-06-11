/**
 * Provides shared React rendering helpers for integration tests so each spec can focus on
 * workflow assertions.
 */
import { render } from '@testing-library/react';
import type { ReactElement } from 'react';

/**
 * Renders or coordinates render App for the Render App UI flow.
 */
export function renderApp(ui: ReactElement) {
  return render(ui);
}
