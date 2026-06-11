/**
 * Defines TypeScript contracts for Calendar configuration. These shapes mirror backend
 * responses, project files, or shared UI state used by the world code.
 */
import type {
  ProjectWorkspace,
  WorkspaceProjectCalendar,
} from '../workspace/projectWorkspace.types';

/**
 * Names the Calendar Configuration contract so related code can share one typed shape.
 */
export type CalendarConfiguration = WorkspaceProjectCalendar;

/**
 * Describes the Calendar Configuration Result shape used by the Calendar configuration
 * workflow.
 */
export interface CalendarConfigurationResult {
  calendar: CalendarConfiguration;
  display_label: string;
  workspace: ProjectWorkspace;
}
