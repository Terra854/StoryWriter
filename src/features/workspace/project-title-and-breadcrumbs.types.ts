/**
 * Defines TypeScript contracts for Project title and breadcrumbs. These shapes mirror backend
 * responses, project files, or shared UI state used by the workspace code.
 */
/**
 * Exports the data contract consumed by the project title and breadcrumbs workflow.
 */
export interface ProjectTitleBreadcrumbs {
  appName: string;
  projectName: string;
  storyName: string;
  documentTitle: string;
}
