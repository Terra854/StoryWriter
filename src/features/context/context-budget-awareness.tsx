/**
 * Renders the Context budget awareness interface for the context feature. Components here
 * translate props and store state into author-facing controls.
 */
import { contextBudgetPercent } from './context-budget-awareness.store';
import type { ContextBudgetAwarenessResult } from './context-budget-awareness.types';

/**
 * Describes the Context Budget Awareness View Props shape used by the Context budget awareness
 * workflow.
 */
interface ContextBudgetAwarenessViewProps {
  budget: ContextBudgetAwarenessResult | null | undefined;
}

/**
 * Renders or coordinates Context Budget Awareness View for the Context budget awareness UI
 * flow.
 */
export function ContextBudgetAwarenessView({ budget }: ContextBudgetAwarenessViewProps) {
  if (!budget) return null;

  const { summary, warnings } = budget;
  const percent = contextBudgetPercent(summary);
  const severity =
    summary.severity === 'over_limit'
      ? 'over-limit'
      : summary.severity === 'warning'
        ? 'warning'
        : 'ok';

  return (
    <section className={`context-budget-card ${severity}`} aria-label="Context budget">
      <div className="context-budget-head">
        <span>Source estimate</span>
        <strong>
          {summary.estimated_input_tokens.toLocaleString()} / {summary.limit.toLocaleString()}{' '}
          tokens
        </strong>
      </div>
      <div className="context-budget-meter" aria-hidden="true">
        <i style={{ width: `${percent}%` }} />
      </div>
      <div className="context-budget-meta">
        <span>{summary.included_count} {summary.included_count === 1 ? 'candidate' : 'candidates'}</span>
        <span>{summary.excluded_count} excluded</span>
        <span>{summary.truncated_count} truncated</span>
      </div>
      <p>{summary.message}</p>
      {warnings.length > 0 && (
        <ul>
          {warnings.map((warning) => (
            <li key={warning}>{warning}</li>
          ))}
        </ul>
      )}
    </section>
  );
}
