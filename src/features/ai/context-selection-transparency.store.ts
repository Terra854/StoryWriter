/**
 * Owns client-side state transitions for Context selection transparency. Views use this store
 * so loading, selection, and dirty-state decisions remain centralized.
 */
/**
 * Re-exports context selection helpers from the context assembly store so transparency views
 * share the same row projection and summary logic.
 */
export {
  contextPlanHasSelectableContext,
  contextPlanSummary,
  contextSelectionRows,
} from './context-assembly-from-worldbuilding.store';
export type {
  ContextSelectionRow,
  ContextSelectionState,
} from './context-assembly-from-worldbuilding.store';
