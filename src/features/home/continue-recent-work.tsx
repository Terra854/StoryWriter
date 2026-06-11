/**
 * Renders the Continue recent work interface for the home feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { ProjectDocumentContent } from '../workspace/projectWorkspace.types';

/**
 * Describes the Continue Recent Work Badge Props shape used by the Continue recent work
 * workflow.
 */
interface ContinueRecentWorkBadgeProps {
  activeDocument: ProjectDocumentContent | null;
  dirty: boolean;
}

/**
 * Renders or coordinates Continue Recent Work Badge for the Continue recent work UI flow.
 */
export function ContinueRecentWorkBadge({ activeDocument, dirty }: ContinueRecentWorkBadgeProps) {
  if (!activeDocument) {
    return null;
  }

  return (
    <span className="home-recent-branch">
      {activeDocument.title}
      {dirty ? ' *' : ''}
    </span>
  );
}
