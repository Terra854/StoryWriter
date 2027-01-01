/** A derived review queue. Original observations and continuity decisions remain independent. */
import { useMemo, useState } from 'react';
import { isReviewClosed, type ReviewItem } from './library';
import { PlanningSourceButton } from '../planning/source-button';
import { currentQueueEvidence, existingTask, resolvePlans } from './queue-source';
import { reviewProvenance } from '../continuity/continuity-proof';
import type { QueueProps } from './queue-types';
import './queue.css';

const names: Record<string, string> = {
  author: 'Author',
  planning: 'Narrative planning',
  annotation: 'Annotation follow-up',
  craft: 'Craft',
  continuity: 'Continuity',
  suggestion: 'AI suggestion',
  feedback: 'Reader feedback',
};

/** Keep unfamiliar source labels readable, including older hand-authored origins. */
function sourceLabel(origin: string) {
  return Object.prototype.hasOwnProperty.call(names, origin) ? names[origin] : origin;
}

/** Expose one historical decision at a time. The native importer rechecks owner and decision token. */
function PriorPlan({
  row,
  props,
}: {
  row: ReturnType<typeof resolvePlans>['resolved'][number];
  props: QueueProps;
}) {
  const { library, onOpenItem } = props;
  const { plan, story, chapter } = row;
  const [confirm, setConfirm] = useState(false);
  const [completionVersion, setCompletionVersion] = useState<string>();
  const [error, setError] = useState(false);
  const existing = existingTask(
    library.data?.items ?? [],
    story.id,
    chapter.id,
    'continuity',
    plan.issue_id,
  );
  if (existing)
    return (
      <article>
        <strong>
          {story.name} · {chapter.title}
        </strong>
        <p>Already in the notebook · {existing.title}</p>
        <button type="button" className="chip" onClick={() => onOpenItem(existing.id, story.id)}>
          Open task
        </button>
      </article>
    );
  const title = Array.from('Review continuity in ' + chapter.title)
    .slice(0, 200)
    .join('');
  const body = plan.note?.trim() || 'Run a fresh continuity audit to locate the original issue.';
  const disabled = library.busy || !!library.error || !plan.plan_key || body.length > 16000;
  const save = async () => {
    if (!plan.plan_key || disabled) return;
    setError(false);
    if (
      await library.save({
        action: 'import_plan',
        plan_key: plan.plan_key,
        story_id: story.id,
        title,
        body,
      })
    )
      setCompletionVersion(library.data?.version);
    else setError(true);
  };
  return (
    <article>
      <strong>
        {story.name} · {chapter.title}
      </strong>
      <small>Earlier review note · Check the passages before revising.</small>
      <p>{body}</p>
      <small>
        {plan.updated_at} · {plan.source ? 'Saved plan' : 'Earlier plan with one matching chapter'}
      </small>
      {!plan.plan_key || body.length > 16000 ? (
        <p>Cannot import this plan. Review the decision in a fresh audit.</p>
      ) : completionVersion && completionVersion === library.data?.version ? (
        <p role="status">Plan imported.</p>
      ) : confirm ? (
        <div className="queue-import">
          <strong>{title}</strong>
          <p>
            Import this note as an open task at normal priority. No source quote was saved with
            the plan. Check the passages in a fresh audit and decide whether they conflict.
            The original decision stays unchanged.
          </p>
          <div className="queue-buttons">
            <button
              type="button"
              className="chip on"
              disabled={disabled}
              onClick={() => void save()}
            >
              Import plan
            </button>
            <button
              type="button"
              className="chip"
              disabled={library.busy}
              onClick={() => setConfirm(false)}
            >
              Cancel import
            </button>
          </div>
          {error && (
            <p role="alert">Import failed. Refresh the queue and check the original plan.</p>
          )}
        </div>
      ) : (
        <button className="chip" type="button" disabled={disabled} onClick={() => setConfirm(true)}>
          Review earlier plan
        </button>
      )}
    </article>
  );
}

/** Check on demand. An observation is a historical snapshot, never permission to revise a draft. */
function QueueEntry({ item, props }: { item: ReviewItem; props: QueueProps }) {
  const { workspace, onOpenItem, loadedDocuments } = props;
  const [checking, setChecking] = useState(false);
  const [checked, setChecked] = useState<{ props: QueueProps; current: boolean }>();
  const check = async () => {
    setChecking(true);
    try {
      const current = await currentQueueEvidence(
        workspace,
        loadedDocuments,
        [...(item.anchor ? [item.anchor] : []), ...item.evidence],
        item.dependencies,
      );
      setChecked({ props, current });
    } catch {
      setChecked({ props, current: false });
    } finally {
      setChecking(false);
    }
  };
  const same =
    checked &&
    checked.props.workspace === workspace &&
    checked.props.loadedDocuments === loadedDocuments &&
    checked.props.library.data === props.library.data;
  return (
    <article>
      <small>
        {sourceLabel(item.origin)} ·{' '}
        {workspace.stories.find(
          (s) => s.id === item.story_id && s.project_id === workspace.project_id,
        )?.name ?? 'Unknown story'}{' '}
        · {item.status.replace(/_/g, ' ')}
      </small>
      <strong>{item.title}</strong>
      {item.provenance && <p>{reviewProvenance(item)}</p>}
      <details>
        <summary>Details and sources</summary>
        {item.body && <p>{item.body}</p>}
        {item.anchor ? (
          <blockquote>{item.anchor.quote}</blockquote>
        ) : (
          <p>No primary passage is attached.</p>
        )}
        {item.evidence.map((a, i) => (
          <div key={i}>
            <small>{a.title} · supporting snapshot</small>
            <blockquote>{a.quote}</blockquote>
          </div>
        ))}
        {(item.anchor || item.evidence.length > 0) && (
          <button type="button" className="chip" disabled={checking} onClick={() => void check()}>
            {checking ? 'Checking…' : 'Check sources'}
          </button>
        )}
        {same && (
          <p role="status">
            {checked.current
              ? 'Sources matched at last check.'
              : 'A source changed or is unavailable. Check the original before acting.'}
          </p>
        )}
      </details>
      <button className="chip" type="button" onClick={() => onOpenItem(item.id, item.story_id)}>
        Open {item.kind}
      </button>
      <PlanningSourceButton workspace={workspace} item={item} onOpenPlan={props.onOpenPlan} />
    </article>
  );
}

/** Navigation to a different story resets filters and all unconfirmed imports. */
export function ReviewQueue(props: QueueProps) {
  const { workspace, storyId } = props;
  return (
    <QueueView
      key={JSON.stringify([
        workspace.project_id,
        workspace.resolved_root,
        workspace.root_path,
        storyId,
      ])}
      {...props}
    />
  );
}

/** Author items, incoming feedback and collected tasks share this queue. The notebook owns assignment, editing and completion. */
function QueueView(props: QueueProps) {
  const { workspace, storyId, library } = props;
  const [all, setAll] = useState(!storyId);
  const [filter, setFilter] = useState('');
  const [page, setPage] = useState(0);
  const [planPage, setPlanPage] = useState(0);
  const { data } = library;
  const { resolved, unidentified } = useMemo(
    () => resolvePlans(data?.planned_revisions ?? [], workspace),
    [workspace, data?.planned_revisions],
  );
  const owned = resolved.filter((row) => all || row.story.id === storyId);
  const imported = (data?.items ?? []).filter((i) => all || i.story_id === storyId);
  const items = imported.filter((i) => filter === '' || filter === i.origin);
  const outstanding = items.filter((i) => !isReviewClosed(i)).length;
  const pages = (count: number) => Math.max(0, Math.ceil(count / 12) - 1);
  const at = Math.min(page, pages(items.length)),
    priorAt = Math.min(planPage, pages(owned.length));
  return (
    <section className="review-queue" aria-label="Review queue">
      <div className="queue-buttons">
        <strong>Review queue</strong>
        <button type="button" className="chip" disabled={library.busy} onClick={library.refresh}>
          Refresh queue
        </button>
      </div>
      {storyId && (
        <label>
          Queue scope
          <select
            value={all ? 'all' : 'story'}
            onChange={(e) => {
              setAll(e.target.value === 'all');
              setPage(0);
              setPlanPage(0);
              setFilter('');
            }}
          >
            <option value="story">Current story</option>
            <option value="all">All stories</option>
          </select>
        </label>
      )}
      {!data ? (
        <p role="status">
          {library.busy ? 'Loading notebook…' : 'No notebook available. Refresh to try again.'}
        </p>
      ) : (
        <>
          <p>
            Review notes, tasks and reader feedback together. Closing a task leaves its original
            decision unchanged.
          </p>
          <label>
            Item source
            <select
              value={filter}
              onChange={(e) => {
                setFilter(e.target.value);
                setPage(0);
              }}
            >
              <option value="">All sources</option>
              {Array.from(new Set([...Object.keys(names), ...imported.map((i) => i.origin)])).map(
                (origin) => (
                  <option key={origin} value={origin}>
                    {sourceLabel(origin)}
                  </option>
                ),
              )}
            </select>
          </label>
          <p role="status">
            {outstanding} outstanding · {items.length - outstanding} closed
          </p>
          {items.length === 0 && (
            <p>
              No items in this view. Add a finding from Craft review or Continuity, or keep a
              pending AI suggestion as a task.
            </p>
          )}
          {items.slice(at * 12, (at + 1) * 12).map((item) => (
            <QueueEntry key={item.id + item.updated_at} item={item} props={props} />
          ))}
          {pages(items.length) > 0 && (
            <div className="queue-buttons">
              <button type="button" className="chip" disabled={!at} onClick={() => setPage(at - 1)}>
                Previous items
              </button>
              <button
                type="button"
                className="chip"
                disabled={at >= pages(items.length)}
                onClick={() => setPage(at + 1)}
              >
                Next items
              </button>
            </div>
          )}
          {(!filter || filter === 'continuity') && (
            <>
              <h4>Earlier continuity plans · {owned.length}</h4>
              {data.planned_warning && <p role="alert">{data.planned_warning}</p>}
              {unidentified > 0 && (
                <p>
                  We cannot identify one chapter or a unique decision for {unidentified} earlier{' '}
                  {unidentified === 1 ? 'plan' : 'plans'} in this project. Run a fresh audit to
                  review them.
                </p>
              )}
              {!owned.length && !data.planned_warning && <p>No importable plans for this scope.</p>}
              {owned.slice(priorAt * 12, (priorAt + 1) * 12).map((row) => (
                <PriorPlan key={row.plan.plan_key} row={row} props={props} />
              ))}
              {pages(owned.length) > 0 && (
                <div className="queue-buttons">
                  <button
                    type="button"
                    className="chip"
                    disabled={!priorAt}
                    onClick={() => setPlanPage(priorAt - 1)}
                  >
                    Previous plans
                  </button>
                  <button
                    type="button"
                    className="chip"
                    disabled={priorAt >= pages(owned.length)}
                    onClick={() => setPlanPage(priorAt + 1)}
                  >
                    Next plans
                  </button>
                </div>
              )}
            </>
          )}
        </>
      )}
    </section>
  );
}
