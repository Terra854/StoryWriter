/** A local preview separates a source observation from the author's decision to keep a task. */
import { useLayoutEffect, useRef, useState } from 'react';
import { usePrivateDraft } from '../workspace/private-drafts';
import { newReviewItem, type ReviewItem } from './library';
import { existingTask, queueTarget } from './queue-source';
import type { QueueCandidate, ReviewImports } from './queue-types';
import './queue.css';

/** Do not reuse a pending draft when an audit reruns or a later scene changes the evidence. */
export function QueueImport({
  candidate,
  review,
}: {
  candidate: QueueCandidate;
  review: ReviewImports;
}) {
  const { library, workspace } = review;
  const { anchor, origin, originKey } = candidate;
  const { story_id, document_id } = anchor.source;
  if (
    !story_id ||
    (review.storyId && review.storyId !== story_id) ||
    anchor.source.project_id !== workspace.project_id
  )
    return null;
  const previous = existingTask(
    library.data?.items ?? [],
    story_id,
    document_id,
    origin,
    originKey,
  );
  if (previous)
    return (
      <button
        className="chip"
        type="button"
        onClick={() => review.onOpenItem(previous.id, previous.story_id)}
      >
        Open existing task
      </button>
    );
  const identity = JSON.stringify([
    workspace.project_id,
    workspace.resolved_root,
    origin,
    originKey,
    story_id,
    document_id,
    candidate.title,
    candidate.body,
    anchor.version,
    candidate.evidence.map((a) => [a.source, a.version, a.start, a.end]),
    candidate.dependencies,
    candidate.provenance,
  ]);
  return <TaskPreview key={identity} identity={identity} review={review} candidate={candidate} />;
}

/** Recheck the source and the notebook immediately before handing off to guarded storage. */
function TaskPreview({ review, candidate, identity }: {
  review: ReviewImports;
  candidate: QueueCandidate;
  identity: string;
}) {
  const { library } = review;
  const [draft, setDraft, clearSubmitted] = usePrivateDraft<{
    title: string;
    body: string;
    priority: ReviewItem['priority'];
  }>(
    'queue:' + identity, 'Review queue task',
  );
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState('');
  const [created, setCreated] = useState(false);
  const latest = useRef<ReviewImports | null>(review);
  useLayoutEffect(() => {
    latest.current = review;
    return () => {
      latest.current = null;
    };
  }, [review]);
  const { anchor, evidence, dependencies } = candidate;
  const busy = checking || library.busy;
  if (created) return <p role="status">Review task created.</p>;
  if (!draft)
    return (
      <div className="queue-import">
        <button
          className="chip"
          type="button"
          disabled={!library.data || busy}
          onClick={() => setDraft({
            title: Array.from(candidate.title).slice(0, 200).join(''),
            body: candidate.body,
            priority: candidate.priority,
          })}
        >
          Add to review queue
        </button>
        {!library.data && library.error && (
          <button type="button" className="chip" onClick={library.refresh}>
            Retry notebook
          </button>
        )}
      </div>
    );
  const { title, body } = draft;
  const overLimit =
    evidence.length > 32 ||
    dependencies.length > 128 ||
    [anchor, ...evidence].some((a) => a.quote.length > 4000);
  const confirm = async () => {
    if (!library.data || busy || overLimit || !title.trim() || body.length > 16000) return;
    setError('');
    setChecking(true);
    try {
      const target = await queueTarget(review, candidate);
      const now = latest.current;
      if (!now) return;
      if (
        !target ||
        now.workspace !== review.workspace ||
        now.tabs !== review.tabs ||
        now.loadedDocuments !== review.loadedDocuments ||
        now.library.data !== library.data ||
        now.library.busy
      ) {
        setError(
          'The notebook or a source changed. Check the evidence again before creating a task.',
        );
        return;
      }
      const change = {
        action: 'save_item' as const,
        target,
        item: {
          ...newReviewItem(target.story_id, 'task'),
          document_id: target.document_id,
          title: title.trim(),
          body,
          category: candidate.category,
          priority: draft.priority,
          origin: candidate.origin,
          origin_key: candidate.originKey,
          provenance: candidate.provenance,
          evidence,
          dependencies,
        },
      };
      const saved = await (library.saveDraft?.(change, clearSubmitted) ?? library.save(change));
      if (saved) {
        clearSubmitted();
        setCreated(true);
      } else setError('The task was not saved. Refresh the notebook and review again.');
    } catch {
      setError('The source could not be verified. Refresh the review and try again.');
    } finally {
      setChecking(false);
    }
  };
  return (
    <div className="queue-import" role="group" aria-label="Review task preview">
      <strong>{candidate.provenance}</strong>
      {candidate.origin === 'continuity' && (
        <p>You decide whether these passages conflict. Creating a task keeps the question open.</p>
      )}
      <p>
        The notebook keeps these quotes and a little surrounding text to locate them. The manuscript
        and the original decision stay unchanged.
      </p>
      {[anchor, ...evidence].map((a, index) => (
        <div key={index}>
          <strong>
            {index ? 'Supporting source' : 'Task location'} · {a.title}
          </strong>
          <blockquote>{a.quote}</blockquote>
        </div>
      ))}
      <label>
        Task title
        <input
          maxLength={200}
          value={title}
          disabled={busy}
          onChange={(e) => setDraft({ ...draft, title: e.target.value })}
        />
      </label>
      <label>
        Task note
        <textarea
          rows={3}
          maxLength={16000}
          value={body}
          disabled={busy}
          onChange={(e) => setDraft({ ...draft, body: e.target.value })}
        />
      </label>
      {candidate.origin === 'continuity' && (
        <label>
          Task priority
          <select
            value={draft.priority}
            disabled={busy}
            onChange={(event) =>
              setDraft({ ...draft, priority: event.target.value as ReviewItem['priority'] })
            }
          >
            <option value="low">Low</option>
            <option value="normal">Normal</option>
            <option value="high">High</option>
          </select>
        </label>
      )}
      {overLimit && (
        <p role="alert">
          This finding has more evidence than one task can store. Review it at the source.
        </p>
      )}
      {body.length > 16000 && <p role="alert">Shorten the task note to 16,000 characters.</p>}
      {(error || library.error) && <p role="alert">{error || library.error}</p>}
      <div className="queue-buttons">
        <button
          className="chip on"
          type="button"
          disabled={busy || !library.data || overLimit || !title.trim() || body.length > 16000}
          onClick={() => void confirm()}
        >
          {checking ? 'Checking sources…' : 'Create review task'}
        </button>
        <button
          className="chip"
          type="button"
          disabled={busy}
          onClick={() => {
            setError('');
            setDraft(null);
          }}
        >
          Cancel task
        </button>
        {library.error && (
          <button type="button" className="chip" disabled={busy} onClick={library.refresh}>
            Refresh notebook
          </button>
        )}
      </div>
    </div>
  );
}
