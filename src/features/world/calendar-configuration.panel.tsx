/**
 * Renders the side-panel surface for Calendar configuration. The panel presents derived
 * project state while persistence continues through feature APIs.
 */
import type { CalendarConfiguration } from './calendar-configuration.types';
import {
  calendarPreviewLabel,
  normalizeCalendarConfiguration,
} from './calendar-configuration.store';

/**
 * Renders or coordinates Calendar Configuration Panel for the Calendar configuration UI flow.
 */
export function CalendarConfigurationPanel({
  calendar,
}: {
  calendar: Partial<CalendarConfiguration> | null | undefined;
}) {
  return <span>{calendarPreviewLabel(normalizeCalendarConfiguration(calendar))}</span>;
}
