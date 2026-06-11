/**
 * Wraps Tauri command calls for Working menu bar. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  WorkingMenuBarStatus,
  WorkingMenuCommandStatus,
  WorkingMenuContext,
} from './working-menu-bar.types';

/**
 * Describes the Working Menu Command Status Response shape used by the Working menu bar
 * workflow.
 */
interface WorkingMenuCommandStatusResponse {
  menu: string;
  action: string;
  label: string;
  enabled: boolean;
  disabled_reason: string | null;
}

/**
 * Describes the Working Menu Bar Status Response shape used by the Working menu bar workflow.
 */
interface WorkingMenuBarStatusResponse {
  commands: WorkingMenuCommandStatusResponse[];
}

/** Calls the backend command that performs the get working menu bar status workflow. */
export async function getWorkingMenuBarStatus(
  context: WorkingMenuContext,
): Promise<WorkingMenuBarStatus> {
  const response = await invokeCommand<WorkingMenuBarStatusResponse>('working_menu_bar_status', {
    request: {
      project_open: context.projectOpen,
      active_document: context.activeDocument,
      ai_configured: context.aiConfigured,
      unsaved_changes: context.unsavedChanges,
    },
  });

  return {
    commands: response.commands.map(toCommandStatus),
  };
}

/**
 * Performs the to Command Status operation used by the Working menu bar workflow.
 */
function toCommandStatus(command: WorkingMenuCommandStatusResponse): WorkingMenuCommandStatus {
  return {
    menu: command.menu,
    action: command.action,
    label: command.label,
    enabled: command.enabled,
    disabledReason: command.disabled_reason ?? undefined,
  };
}
