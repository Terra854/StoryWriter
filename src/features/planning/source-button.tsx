/** Offer the original plan to the author without inferring identity from a task's editable title. */
import type { ReviewItem } from '../review/library';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { taskTarget, type PlanningTarget } from './navigation';

/** The planning workspace resolves this identity against freshly loaded data before focusing. */
export function PlanningSourceButton({
  workspace,
  item,
  onOpenPlan,
}: {
  workspace: ProjectWorkspace;
  item: ReviewItem;
  onOpenPlan?: (target: PlanningTarget) => void;
}) {
  if (item.origin !== 'planning' || !onOpenPlan) return null;
  const target = taskTarget(workspace, item);
  if (!target) return <small>The original planning reference is unavailable.</small>;
  return (
    <button className="chip" type="button" onClick={() => onOpenPlan(target)}>
      {target.beatId ? 'Open planning beat' : 'Open planning track'}
    </button>
  );
}
