/**
 * Owns client-side state transitions for Activity bar modes. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { ActivityModeId, ActivityModeState } from './activity-bar-modes.types';

/**
 * Performs the build Activity Mode State operation used by the Activity bar modes workflow.
 */
export function buildActivityModeState(
  id: ActivityModeId,
  context: { documentCount: number; aiConfigured: boolean; revisionCount: number },
): ActivityModeState {
  if (id === 'files') {
    return {
      id,
      title: 'Stories',
      enabled: true,
      itemCount: context.documentCount,
      emptyMessage: 'Create a story or chapter to populate the project tree.',
    };
  }
  if (id === 'search') {
    return {
      id,
      title: 'Search',
      enabled: true,
      itemCount: context.documentCount,
      emptyMessage: 'Search indexing will populate from saved project files.',
    };
  }
  if (id === 'history') {
    return {
      id,
      title: 'Revisions',
      enabled: true,
      itemCount: context.revisionCount,
      emptyMessage: 'Saved edits will create revision entries as document workflows expand.',
    };
  }
  return {
    id,
    title: 'AI',
    enabled: context.aiConfigured,
    itemCount: 0,
    emptyMessage: 'Configure a model profile before running AI workflows.',
  };
}
