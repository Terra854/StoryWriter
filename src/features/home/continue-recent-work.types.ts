/**
 * Defines TypeScript contracts for Continue recent work. These shapes mirror backend
 * responses, project files, or shared UI state used by the home code.
 */
import type { ProjectDocumentContent, ProjectWorkspace } from '../workspace/projectWorkspace.types';

/**
 * Describes the Continue Recent Work State shape used by the Continue recent work workflow.
 */
export interface ContinueRecentWorkState {
  workspace: ProjectWorkspace | null;
  activeDocument: ProjectDocumentContent | null;
  dirty: boolean;
  saving: boolean;
}
