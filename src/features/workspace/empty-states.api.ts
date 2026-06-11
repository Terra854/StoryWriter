/**
 * Wraps Tauri command calls for Empty states. Keeping backend invocations here makes payload
 * changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { WorkspaceEmptyState, WorkspaceEmptyStateContext } from './empty-states.types';

/**
 * Describes the Empty State Response shape used by the Empty states workflow.
 */
interface EmptyStateResponse {
  states: Array<{
    surface: WorkspaceEmptyState['surface'];
    title: string;
    message: string;
    action_label?: string | null;
  }>;
}

/** Calls the backend command that performs the load workspace empty states workflow. */
export async function loadWorkspaceEmptyStates(
  context: WorkspaceEmptyStateContext,
): Promise<WorkspaceEmptyState[]> {
  const response = await invokeCommand<EmptyStateResponse>('empty_state_status', {
    request: {
      story_count: context.storyCount,
      document_count: context.documentCount,
      world_category_count: context.worldCategoryCount,
      world_entry_count: context.worldEntryCount,
      revision_count: context.revisionCount,
      model_profile_count: context.modelProfileCount,
      active_document: context.activeDocument,
    },
  });

  return response.states.map((state) => ({
    surface: state.surface,
    title: state.title,
    message: state.message,
    actionLabel: state.action_label ?? undefined,
  }));
}
