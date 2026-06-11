/**
 * Owns client-side state transitions for Calendar configuration. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { CalendarConfiguration } from './calendar-configuration.types';

/**
 * Stores the DEFAULT CALENDAR CONFIGURATION value used by the Calendar configuration workflow.
 */
export const DEFAULT_CALENDAR_CONFIGURATION: CalendarConfiguration = {
  era_name: 'Common Era',
  year_prefix: '',
  year_suffix: '',
  present_year: 0,
  month_names: [],
  days_per_year: 365,
  display_format: 'year',
};

/**
 * Performs the normalize Calendar Configuration operation used by the Calendar configuration
 * workflow.
 */
export function normalizeCalendarConfiguration(
  calendar: Partial<CalendarConfiguration> | null | undefined,
): CalendarConfiguration {
  return {
    ...DEFAULT_CALENDAR_CONFIGURATION,
    ...(calendar ?? {}),
    era_name:
      (calendar?.era_name ?? DEFAULT_CALENDAR_CONFIGURATION.era_name).trim() || 'Common Era',
    year_prefix: (calendar?.year_prefix ?? '').trim(),
    year_suffix: (calendar?.year_suffix ?? '').trim(),
    month_names: (calendar?.month_names ?? [])
      .map((month) => month.trim())
      .filter((month) => month.length > 0),
    days_per_year: Math.max(1, Number(calendar?.days_per_year ?? 365) || 365),
    display_format: (calendar?.display_format ?? 'year').trim() || 'year',
  };
}

/**
 * Performs the format Calendar Year operation used by the Calendar configuration workflow.
 */
export function formatCalendarYear(year: number, calendar: CalendarConfiguration): string {
  const normalized = normalizeCalendarConfiguration(calendar);
  return (
    [normalized.year_prefix, String(year), normalized.year_suffix]
      .filter((part) => part.trim().length > 0)
      .join(' ')
      .trim() || String(year)
  );
}

/**
 * Performs the calendar Preview Label operation used by the Calendar configuration workflow.
 */
export function calendarPreviewLabel(calendar: CalendarConfiguration): string {
  const normalized = normalizeCalendarConfiguration(calendar);
  const month = normalized.month_names[0] ?? 'no named months';
  return `${normalized.era_name} · now ${formatCalendarYear(
    normalized.present_year,
    normalized,
  )} · ${normalized.days_per_year} days/year · ${month}`;
}
