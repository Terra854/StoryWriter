/**
 * Defines TypeScript contracts for Close project safely. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
/**
 * Exports the data contract consumed by the close project safely workflow.
 */
export interface CloseProjectSafetyState {
  dirtyCount: number;
  canCloseImmediately: boolean;
  message: string;
}
