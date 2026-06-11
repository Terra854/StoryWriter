/**
 * Wraps Tauri command calls for Responsive workspace panels. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ResponsiveWorkspacePanelMode,
  ResponsiveWorkspacePanelPreference,
  ResponsiveWorkspacePanelsState,
} from './responsive-workspace-panels.types';

/**
 * Describes the Responsive Workspace Panels Request shape used by the Responsive workspace
 * panels workflow.
 */
export interface ResponsiveWorkspacePanelsRequest {
  viewportWidth?: number;
  mode?: ResponsiveWorkspacePanelMode;
  projectOpen: boolean;
  focusMode: boolean;
  sidebarVisible: boolean;
  contextVisible: boolean;
  contextRevealMode: boolean;
  preferredPanel?: ResponsiveWorkspacePanelPreference;
}

/**
 * Performs the responsive Workspace Panels Status operation used by the Responsive workspace
 * panels workflow.
 */
export function responsiveWorkspacePanelsStatus(
  request: ResponsiveWorkspacePanelsRequest,
): Promise<ResponsiveWorkspacePanelsState> {
  return invokeCommand<ResponsiveWorkspacePanelsState>('responsive_workspace_panels_status', {
    request,
  });
}
