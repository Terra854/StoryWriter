/**
 * Renders the side-panel surface for Time aware world state. The panel presents derived
 * project state while persistence continues through feature APIs.
 */
import type { TimeAwareWorldState } from './time-aware-world-state.types';

/**
 * Describes the Time Aware World State Panel Props shape used by the Time aware world state
 * workflow.
 */
interface TimeAwareWorldStatePanelProps {
  state: TimeAwareWorldState | null;
}

/**
 * Renders or coordinates Time Aware World State Panel for the Time aware world state UI flow.
 */
export function TimeAwareWorldStatePanel({ state }: TimeAwareWorldStatePanelProps) {
  if (!state) return null;

  return (
    <aside data-testid="time-aware-world-state-panel">
      <strong>{state.active_facts.length}</strong> inferred active facts for {state.year}
    </aside>
  );
}
