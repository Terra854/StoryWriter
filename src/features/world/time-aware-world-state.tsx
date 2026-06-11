/**
 * Renders the Time aware world state interface for the world feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { TimeAwareWorldState } from './time-aware-world-state.types';

/**
 * Describes the Time Aware World State View Props shape used by the Time aware world state
 * workflow.
 */
interface TimeAwareWorldStateViewProps {
  state: TimeAwareWorldState | null;
}

/**
 * Renders or coordinates Time Aware World State View for the Time aware world state UI flow.
 */
export function TimeAwareWorldStateView({ state }: TimeAwareWorldStateViewProps) {
  if (!state) {
    return <div data-testid="time-aware-world-state">No world state selected.</div>;
  }

  return (
    <section data-testid="time-aware-world-state">
      <h3>{state.entry.name}</h3>
      <p>Inferred for {state.year}</p>
      <ul>
        {state.active_facts.map((fact) => (
          <li key={fact.id ?? `${fact.predicate}:${fact.value}`}>
            {fact.predicate}: {fact.value}
          </li>
        ))}
      </ul>
    </section>
  );
}
