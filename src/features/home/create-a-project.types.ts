/**
 * Defines TypeScript contracts for Create a project. These shapes mirror backend responses,
 * project files, or shared UI state used by the home code.
 */
import type { Project } from '../../store';

/**
 * Describes the Create Project Form State shape used by the Create a project workflow.
 */
export interface CreateProjectFormState {
  name: string;
}

/**
 * Describes the Create Project Request shape used by the Create a project workflow.
 */
export interface CreateProjectRequest {
  name: string;
  parentPath: string;
}

/**
 * Describes the Create Project Response shape used by the Create a project workflow.
 */
export interface CreateProjectResponse {
  project: Project;
}
