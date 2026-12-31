/** Keep a library form bound to its original project and exact reviewed source. */
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/** Native SaveGuard subset required by destructive and structural world commands. */
export interface WorldLibraryGuard {
  expected_project_id: string;
  expected_root: string;
  expected_disk_version: string;
}

/** Capture primitive identities with the form fields, never from a subsequent refresh. */
export function reviewedLibrary(
  workspace: Pick<ProjectWorkspace, 'project_id' | 'resolved_root'> | null,
  version?: string,
): WorldLibraryGuard | null {
  if (!workspace?.project_id || !workspace.resolved_root || !version) return null;
  return {
    expected_project_id: workspace.project_id,
    expected_root: workspace.resolved_root,
    expected_disk_version: version,
  };
}

/** Reject copied projects and relaunched workspaces before dispatch. Native code checks again. */
export function requireLibraryReview(
  projectId: string,
  workspace: Pick<ProjectWorkspace, 'project_id' | 'resolved_root'> | null,
  review: WorldLibraryGuard | null,
): WorldLibraryGuard {
  if (
    !review?.expected_disk_version ||
    !review.expected_root ||
    !projectId ||
    projectId !== review.expected_project_id ||
    workspace?.project_id !== projectId ||
    workspace.resolved_root !== review.expected_root
  ) {
    throw new Error('Reopen this project and review the world library before saving changes.');
  }
  return review;
}
