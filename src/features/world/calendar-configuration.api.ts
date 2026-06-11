/**
 * Wraps Tauri command calls for Calendar configuration. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  CalendarConfiguration,
  CalendarConfigurationResult,
} from './calendar-configuration.types';

/**
 * Performs the get Calendar Configuration operation used by the Calendar configuration
 * workflow.
 */
export function getCalendarConfiguration(
  projectPath: string,
): Promise<CalendarConfigurationResult> {
  return invokeCommand<CalendarConfigurationResult>('get_calendar_configuration', {
    request: { project_path: projectPath },
  });
}

/**
 * Performs the update Calendar Configuration operation used by the Calendar configuration
 * workflow.
 */
export function updateCalendarConfiguration(
  projectPath: string,
  calendar: CalendarConfiguration,
): Promise<CalendarConfigurationResult> {
  return invokeCommand<CalendarConfigurationResult>('update_calendar_configuration', {
    request: { project_path: projectPath, calendar },
  });
}
