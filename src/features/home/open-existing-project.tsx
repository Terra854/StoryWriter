/**
 * Renders the Open existing project interface for the home feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { StartFromHomeRecentProject } from './start-from-home.types';

/**
 * Describes the Open Existing Project Status Props shape used by the Open existing project
 * workflow.
 */
interface OpenExistingProjectStatusProps {
  project?: StartFromHomeRecentProject | null;
}

/**
 * Renders or coordinates Open Existing Project Status for the Open existing project UI flow.
 */
export function OpenExistingProjectStatus({ project }: OpenExistingProjectStatusProps) {
  if (!project) {
    return null;
  }

  return <div className="feedback-center">Opening {project.name}</div>;
}
