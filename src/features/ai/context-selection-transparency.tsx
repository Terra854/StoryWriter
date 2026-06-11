/**
 * Renders the Context selection transparency interface for the ai feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useState } from 'react';

import {
  contextPlanHasSelectableContext,
  contextPlanSummary,
} from './context-selection-transparency.store';
import type {
  ContextAssemblyItem,
  ContextAssemblyPlan,
} from './context-assembly-from-worldbuilding.types';

/**
 * Describes the Context Selection Transparency View Props shape used by the Context selection
 * transparency workflow.
 */
interface ContextSelectionTransparencyViewProps {
  plan: ContextAssemblyPlan | null | undefined;
}

/**
 * Renders or coordinates Context Selection Transparency View for the Context selection
 * transparency UI flow.
 */
export function ContextSelectionTransparencyView({ plan }: ContextSelectionTransparencyViewProps) {
  const [expanded, setExpanded] = useState(false);

  if (!plan) return null;

  const hasSelectableContext = contextPlanHasSelectableContext(plan);

  return (
    <section className="context-selection-transparency" aria-label="AI context used">
      <button
        type="button"
        className="context-selection-head"
        aria-expanded={expanded}
        onClick={() => setExpanded((current) => !current)}
      >
        <span>Context used</span>
        <span>
          {expanded ? 'Hide' : 'Show'} · {contextPlanSummary(plan)}
        </span>
      </button>
      {expanded && hasSelectableContext ? (
        <div className="context-selection-groups">
          <ContextSelectionGroup title="Included" items={plan.included} />
          <ContextSelectionGroup title="Truncated" items={plan.truncated} />
          <ContextSelectionGroup title="Excluded" items={plan.excluded} />
        </div>
      ) : expanded ? (
        <div className="context-selection-empty">No extra context selected.</div>
      ) : null}
    </section>
  );
}

/**
 * Renders or coordinates Context Selection Group for the Context selection transparency UI
 * flow.
 */
function ContextSelectionGroup({ title, items }: { title: string; items: ContextAssemblyItem[] }) {
  if (items.length === 0) return null;

  return (
    <div className="context-selection-group">
      <div className="context-selection-group-title">{title}</div>
      <div className="context-selection-items">
        {items.map((item) => (
          <div key={`${title}-${item.item_type}-${item.id}`} className="context-selection-item">
            <span>{item.title}</span>
            <small>{item.reason}</small>
          </div>
        ))}
      </div>
    </div>
  );
}
