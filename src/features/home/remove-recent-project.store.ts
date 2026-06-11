/**
 * Owns client-side state transitions for Remove recent project. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { StartFromHomeRecentProject } from './start-from-home.types';

/**
 * Performs the project Can Be Removed From Recents operation used by the Remove recent project
 * workflow.
 */
export function projectCanBeRemovedFromRecents(
  project: StartFromHomeRecentProject | null | undefined,
): boolean {
  return Boolean(project?.root_path);
}

/**
 * Performs the remove Recent Project Status Label operation used by the Remove recent project
 * workflow.
 */
export function removeRecentProjectStatusLabel(projectFilesPreserved: boolean): string {
  return projectFilesPreserved
    ? 'Removed from Recent Projects. Project files were not deleted.'
    : 'Removed missing project from Recent Projects.';
}
