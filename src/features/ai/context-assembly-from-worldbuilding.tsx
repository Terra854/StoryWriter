/**
 * Renders the Context assembly from worldbuilding interface for the ai feature. Components
 * here translate props and store state into author-facing controls.
 */
import { ContextSelectionTransparencyView } from './context-selection-transparency';
import type { ContextAssemblyResponse } from './context-assembly-from-worldbuilding.types';

/**
 * Describes the Context Assembly From Worldbuilding View Props shape used by the Context
 * assembly from worldbuilding workflow.
 */
interface ContextAssemblyFromWorldbuildingViewProps {
  response: ContextAssemblyResponse | null | undefined;
}

/**
 * Renders or coordinates Context Assembly From Worldbuilding View for the Context assembly
 * from worldbuilding UI flow.
 */
export function ContextAssemblyFromWorldbuildingView({
  response,
}: ContextAssemblyFromWorldbuildingViewProps) {
  if (!response) return null;

  return (
    <div className="context-assembly-from-worldbuilding">
      <ContextSelectionTransparencyView plan={response.context_plan} />
    </div>
  );
}
