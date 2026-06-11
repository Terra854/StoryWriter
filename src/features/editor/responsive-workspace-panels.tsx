/**
 * Renders the Responsive workspace panels interface for the editor feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { ResponsiveWorkspacePanelsState } from './responsive-workspace-panels.types';

/**
 * Describes the Responsive Workspace Panels Status Props shape used by the Responsive
 * workspace panels workflow.
 */
interface ResponsiveWorkspacePanelsStatusProps {
  state: ResponsiveWorkspacePanelsState;
}

/**
 * Renders or coordinates Responsive Workspace Panels Status for the Responsive workspace
 * panels UI flow.
 */
export function ResponsiveWorkspacePanelsStatus({ state }: ResponsiveWorkspacePanelsStatusProps) {
  const panelCopy = state.allowBothPanels
    ? 'Both workspace panels available'
    : state.contextVisible
      ? 'Right panel available'
      : 'Left panel available';

  return (
    <div className="responsive-workspace-panel-status" role="status">
      <span>{panelCopy}</span>
      {state.disabledReason && <span>{state.disabledReason}</span>}
    </div>
  );
}
