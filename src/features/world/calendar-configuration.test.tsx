/**
 * Tests Calendar configuration behavior for the world feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app worldbuilding frontend behavior for Calendar Configuration.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { CalendarConfigurationView } from './calendar-configuration';
import {
  calendarPreviewLabel,
  formatCalendarYear,
  normalizeCalendarConfiguration,
} from './calendar-configuration.store';

/**
 * Covers the behavior where the app formats project calendar years with configured labels.
 */
it('formats project calendar years with configured labels', () => {
  const calendar = normalizeCalendarConfiguration({
    era_name: 'Ash Reckoning',
    year_prefix: 'AR',
    year_suffix: 'After Ringfall',
    present_year: 1247,
    days_per_year: 400,
    month_names: ['Ember'],
    display_format: 'year',
  });

  expect(formatCalendarYear(1247, calendar)).toBe('AR 1247 After Ringfall');
  expect(calendarPreviewLabel(calendar)).toContain('Ash Reckoning');
});

/**
 * Covers the behavior where the app renders calendar configuration status without placeholder copy.
 */
it('renders calendar configuration status without placeholder copy', () => {
  render(
    <CalendarConfigurationView
      calendar={{
        era_name: 'Ash Reckoning',
        year_prefix: 'AR',
        year_suffix: '',
        present_year: 1247,
        days_per_year: 400,
        month_names: ['Ember'],
        display_format: 'year',
      }}
    />,
  );

  expect(screen.getByText('Ash Reckoning')).toBeInTheDocument();
  expect(screen.getByText(/now AR 1247/)).toBeInTheDocument();
});
