/**
 * Wraps Tauri command calls for Command palette. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  CommandPaletteContext,
  CommandPaletteItem,
  CommandPaletteResult,
} from './command-palette.types';

/**
 * Describes the Command Palette Item Response shape used by the Command palette workflow.
 */
interface CommandPaletteItemResponse {
  id: string;
  group: string;
  title: string;
  action: string;
  shortcut: string | null;
  enabled: boolean;
  disabled_reason: string | null;
}

/**
 * Describes the Command Palette Response shape used by the Command palette workflow.
 */
interface CommandPaletteResponse {
  items: CommandPaletteItemResponse[];
}

/** Calls the backend command that performs the get command palette items workflow. */
export async function getCommandPaletteItems(
  query: string,
  context: CommandPaletteContext,
): Promise<CommandPaletteResult> {
  const response = await invokeCommand<CommandPaletteResponse>('command_palette_items', {
    request: {
      query,
      project_open: context.projectOpen,
      active_document: context.activeDocument,
      ai_configured: context.aiConfigured,
      unsaved_changes: context.unsavedChanges,
    },
  });

  return {
    items: response.items.map(toCommandPaletteItem),
  };
}

/**
 * Performs the to Command Palette Item operation used by the Command palette workflow.
 */
function toCommandPaletteItem(item: CommandPaletteItemResponse): CommandPaletteItem {
  return {
    id: item.id,
    group: item.group,
    title: item.title,
    action: item.action,
    shortcut: item.shortcut ?? undefined,
    enabled: item.enabled,
    disabledReason: item.disabled_reason ?? undefined,
  };
}
