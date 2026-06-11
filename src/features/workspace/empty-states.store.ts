/**
 * Owns client-side state transitions for Empty states. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type {
  WorkspaceEmptyState,
  WorkspaceEmptyStateContext,
  WorkspaceEmptyStateSurface,
} from './empty-states.types';

/**
 * Stores the EMPTY STATES value used by the Empty states workflow.
 */
const EMPTY_STATES: Record<WorkspaceEmptyStateSurface, WorkspaceEmptyState> = {
  stories: {
    surface: 'stories',
    title: 'No stories yet',
    message: 'Create a story to start building this project.',
    actionLabel: 'New story',
  },
  storyDocuments: {
    surface: 'storyDocuments',
    title: 'No chapters yet',
    message: 'Add a chapter to this story when you are ready to write.',
    actionLabel: 'New chapter',
  },
  worldCategories: {
    surface: 'worldCategories',
    title: 'No world categories yet',
    message:
      'Add a category before creating characters, locations, factions, or other world entries.',
    actionLabel: 'Add category',
  },
  worldEntries: {
    surface: 'worldEntries',
    title: 'No world entries yet',
    message:
      'Create entries after adding categories so context and AI workflows have project lore to use.',
    actionLabel: 'New entry',
  },
  search: {
    surface: 'search',
    title: 'Nothing to search yet',
    message: 'Saved manuscripts and world entries will appear here once this project has content.',
  },
  revisions: {
    surface: 'revisions',
    title: 'No revisions yet',
    message: 'Save a document to create its first revision snapshot.',
  },
  context: {
    surface: 'context',
    title: 'No context yet',
    message: 'Open a document or create world entries to build useful context.',
  },
  assistant: {
    surface: 'assistant',
    title: 'No assistant context yet',
    message: 'Open a document and configure a model profile before asking the assistant.',
  },
};

/**
 * Performs the workspace Empty State operation used by the Empty states workflow.
 */
export function workspaceEmptyState(surface: WorkspaceEmptyStateSurface): WorkspaceEmptyState {
  return EMPTY_STATES[surface];
}

/**
 * Performs the workspace Empty States For Context operation used by the Empty states workflow.
 */
export function workspaceEmptyStatesForContext(
  context: WorkspaceEmptyStateContext,
): WorkspaceEmptyState[] {
  const states: WorkspaceEmptyState[] = [];
  if (context.storyCount === 0) states.push(EMPTY_STATES.stories);
  if (context.storyCount > 0 && context.documentCount === 0)
    states.push(EMPTY_STATES.storyDocuments);
  if (context.worldCategoryCount === 0) states.push(EMPTY_STATES.worldCategories);
  if (context.worldCategoryCount > 0 && context.worldEntryCount === 0)
    states.push(EMPTY_STATES.worldEntries);
  if (context.documentCount === 0 && context.worldEntryCount === 0)
    states.push(EMPTY_STATES.search);
  if (context.revisionCount === 0) states.push(EMPTY_STATES.revisions);
  if (!context.activeDocument && context.worldEntryCount === 0) states.push(EMPTY_STATES.context);
  if (!context.activeDocument || context.modelProfileCount === 0)
    states.push(EMPTY_STATES.assistant);
  return states;
}
