/**
 * Owns client-side state transitions for Manage recent projects. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { StartFromHomeRecentProject } from './start-from-home.types';

/**
 * Describes the Recent Projects Summary shape used by the Manage recent projects workflow.
 */
export interface RecentProjectsSummary {
  total: number;
  available: number;
  missing: number;
  newestProjectName: string | null;
}

/**
 * Performs the summarize Recent Projects operation used by the Manage recent projects
 * workflow.
 */
export function summarizeRecentProjects(
  recentProjects: StartFromHomeRecentProject[],
): RecentProjectsSummary {
  const availableProjects = recentProjects.filter((project) => !project.missing);
  const missingProjects = recentProjects.filter((project) => project.missing);
  return {
    total: recentProjects.length,
    available: availableProjects.length,
    missing: missingProjects.length,
    newestProjectName: availableProjects[0]?.name ?? null,
  };
}

/**
 * Performs the remove Recent Project From List operation used by the Manage recent projects
 * workflow.
 */
export function removeRecentProjectFromList(
  recentProjects: StartFromHomeRecentProject[],
  rootPath: string,
): StartFromHomeRecentProject[] {
  return recentProjects.filter((project) => project.root_path !== rootPath);
}
