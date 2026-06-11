/**
 * Defines TypeScript contracts for Open existing project. These shapes mirror backend
 * responses, project files, or shared UI state used by the home code.
 */
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { Project } from '../../store';

/**
 * Describes the Open Existing Project Result shape used by the Open existing project workflow.
 */
export interface OpenExistingProjectResult {
  project: Project;
  workspace: ProjectWorkspace;
}
