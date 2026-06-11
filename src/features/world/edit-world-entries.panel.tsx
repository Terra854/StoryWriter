/**
 * Renders the side-panel surface for Edit world entries. The panel presents derived project
 * state while persistence continues through feature APIs.
 */
import type { WorldEntryDetails, WorldEntryEditProposal } from './edit-world-entries.types';

/**
 * Describes the Edit World Entries Panel State shape used by the Edit world entries workflow.
 */
export interface EditWorldEntriesPanelState {
  details: WorldEntryDetails | null;
  proposal: WorldEntryEditProposal | null;
  loading?: boolean;
  error?: string | null;
}

/**
 * Renders or coordinates world Entry Panel Title for the Edit world entries UI flow.
 */
export function worldEntryPanelTitle(state: EditWorldEntriesPanelState): string {
  if (!state.details) return 'World entry';
  return state.details.entry.name;
}

/**
 * Renders or coordinates world Entry Panel Preview for the Edit world entries UI flow.
 */
export function worldEntryPanelPreview(state: EditWorldEntriesPanelState): string {
  if (state.error) return state.error;
  if (state.loading) return 'Loading world entry details...';
  return (
    state.details?.notes?.trim() ||
    state.details?.entry.summary ||
    'Select a world entry to inspect its context.'
  );
}

/**
 * Renders or coordinates world Entry Proposal Status for the Edit world entries UI flow.
 */
export function worldEntryProposalStatus(proposal: WorldEntryEditProposal | null): string {
  return proposal?.status ?? 'none';
}
