/** A local preview separates a source observation from the author's decision to keep a task. */
import { useLayoutEffect, useRef, useState } from 'react';
import { newReviewItem } from './library';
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
  return <TaskPreview key={identity} review={review} candidate={candidate} />;
}

/** Recheck the source and the notebook immediately before handing off to guarded storage. */
function TaskPreview({ review, candidate }: { review: ReviewImports; candidate: QueueCandidate }) {
  const { library } = review;
  const [open, setOpen] = useState(false);
  const [title, setTitle] = useState(Array.from(candidate.title).slice(0, 200).join(''));
  const [body, setBody] = useState(candidate.body);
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
  if (!open)
    return (
      <div className="queue-import">
        <button
          className="chip"
          type="button"
          disabled={!library.data || busy}
          onClick={() => setOpen(true)}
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
      const saved = await library.save({
        action: 'save_item',
        target,
        item: {
          ...newReviewItem(target.story_id, 'task'),
          document_id: target.document_id,
          title: title.trim(),
          body,
          category: candidate.category,
          priority: candidate.priority,
          origin: candidate.origin,
          origin_key: candidate.originKey,
          provenance: candidate.provenance,
          evidence,
          dependencies,
        },
      });
      if (saved) setCreated(true);
      else setError('The task was not saved. Refresh the notebook and review again.');
    } catch {
      setError('The source could not be verified. Refresh the review and try again.');
    } finally {
      setChecking(false);
    }
  };
  return (
    <div className="queue-import" role="group" aria-label="Review task preview">
      <strong>{candidate.provenance}</strong>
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
          onChange={(e) => setTitle(e.target.value)}
        />
      </label>
      <label>
        Task note
        <textarea
          rows={3}
          maxLength={16000}
          value={body}
          disabled={busy}
          onChange={(e) => setBody(e.target.value)}
        />
      </label>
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
            setOpen(false);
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
