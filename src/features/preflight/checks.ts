/** Readiness is advisory. Editorial progress is derived from current records, never a pass label. */
import { isReviewClosed, type ReviewData } from '../review/library';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { CompileScope, MetricRow } from './snapshot';

/** Reading copy checks are independent of editor revision storage and publication consent. */
export const checkLabels = {
  placeholders: 'Placeholder text',
  empty: 'No visible prose',
  unfinished: 'Unfinished chapter status',
  work: 'Unresolved editorial work',
};

/** Persist only for the current panel, without touching settings or the book profile. */
export type Checks = Record<keyof typeof checkLabels, boolean>;

/** Missing coverage cannot be disabled. Only named checks can be turned off. */
export function chapterWarnings(row: MetricRow, checks: Checks) {
  if ('omission' in row) return ['Skipped · ' + row.omission];
  const warnings: string[] = [];
  if (row.projection_error) warnings.push('Visible text unchecked · ' + row.projection_error);
  if (checks.empty && row.visible === false) warnings.push('No visible prose');
  if (checks.placeholders && row.markers)
    warnings.push(row.markers + ' possible placeholder' + (row.markers === 1 ? '' : 's'));
  if (
    checks.unfinished &&
    !/^(?:final|complete|completed|finished|published|ready|done)$/i.test(row.status.trim())
  )
    warnings.push('Check chapter status · ' + (row.status || 'unspecified'));
  return warnings;
}

/** Story-wide work applies to a selection. Chapter work belongs only to its explicit owner.
 * Keep prior continuity plans separate from tasks and avoid double-counting imported decisions. */
export function remainingWork(
  data: ReviewData,
  workspace: ProjectWorkspace,
  story: string,
  selection?: CompileScope,
) {
  const ids = selection && new Set(selection.chapterIds);
  const items = data.items.filter(
    (item) =>
      item.story_id === story &&
      (!ids || !item.document_id || ids.has(item.document_id)) &&
      (item.kind !== 'annotation' || item.annotation_type === 'comment'),
  );
  const tasks = items.filter((item) => item.kind === 'task');
  const closed = tasks.filter(isReviewClosed).length;
  const open = items.filter((item) => !isReviewClosed(item));
  const known = new Set(workspace.documents.filter((d) => d.story_id === story).map((d) => d.id));
  const detached = open.filter((item) => item.document_id && !known.has(item.document_id)).length;
  const imported = new Set(
    tasks
      .filter((item) => item.origin === 'continuity')
      .map((i) => JSON.stringify([i.document_id, i.origin_key])),
  );
  const owners = new Map<string, number>();
  for (const doc of workspace.documents) owners.set(doc.id, (owners.get(doc.id) ?? 0) + 1);
  const plans = new Set<string>();
  let ambiguous = 0;
  for (const plan of data.planned_revisions) {
    const id = plan.document_id;
    if (plan.status !== 'planned_revision' || (ids && !ids.has(id))) continue;
    const src = plan.source;
    if (src?.story_id && src.story_id !== story) continue;
    if (!src && !known.has(id)) continue;
    if (
      src
        ? src.project_id !== workspace.project_id ||
          src.kind !== 'manuscript' ||
          src.document_id !== id ||
          src.story_id !== story ||
          !known.has(id)
        : !!plan.decision_key || owners.get(id) !== 1
    ) {
      ambiguous++;
      continue;
    }
    const key = JSON.stringify([id, plan.issue_id]);
    if (!imported.has(key)) plans.add(key);
  }
  return { tasks: tasks.length, closed, open, detached, plans: plans.size, ambiguous };
}
