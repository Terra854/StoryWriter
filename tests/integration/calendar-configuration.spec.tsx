/**
 * Covers the Calendar configuration workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { renderApp } from './renderApp';
import { screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { CalendarConfigurationPanel } from '../../src/features/world/calendar-configuration.panel';

/**
 * Covers the behavior where the app shows the project calendar preview in integration surfaces.
 */
it('shows the project calendar preview in integration surfaces', () => {
  renderApp(
    <CalendarConfigurationPanel
      calendar={{
        era_name: 'Ash Reckoning',
        year_prefix: 'AR',
        year_suffix: 'After Ringfall',
        present_year: 1247,
        days_per_year: 400,
        month_names: ['Ember'],
        display_format: 'year',
      }}
    />,
  );

  expect(screen.getByText(/Ash Reckoning/)).toBeInTheDocument();
  expect(screen.getByText(/AR 1247 After Ringfall/)).toBeInTheDocument();
});
