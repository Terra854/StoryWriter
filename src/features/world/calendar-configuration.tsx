/**
 * Renders the Calendar configuration interface for the world feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { CalendarConfiguration } from './calendar-configuration.types';
import {
  calendarPreviewLabel,
  normalizeCalendarConfiguration,
} from './calendar-configuration.store';

/**
 * Renders or coordinates Calendar Configuration View for the Calendar configuration UI flow.
 */
export function CalendarConfigurationView({
  calendar,
}: {
  calendar: Partial<CalendarConfiguration> | null | undefined;
}) {
  const normalized = normalizeCalendarConfiguration(calendar);
  return (
    <section aria-label="Calendar configuration">
      <h2>{normalized.era_name}</h2>
      <p>{calendarPreviewLabel(normalized)}</p>
    </section>
  );
}
