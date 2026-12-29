/** Read-only evidence for one Save All operation. Only an explicit retry can request a write. */
import { useState } from 'react';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from './multiple-document-tabs.types';
import {
  canRetryBatchTarget,
  compareSaveBatch,
  type SaveReceipt,
  type BatchTarget,
  type BatchComparison,
} from './save-batch';

/** The parent rechecks the reviewed generation under its synchronous save and close guards. */
export type RetryBatchTarget = (
  batch: SaveReceipt,
  target: BatchTarget,
  tab: OpenDocumentTab,
) => Promise<string>;

/** A receipt proves an acknowledgement. Equality alone cannot establish who wrote a file. */
function diskStatus(target: BatchTarget, row: BatchComparison) {
  if (!row.disk) return 'Missing, unreadable or different owner. No retry.';
  if (target.status === 'saved' && target.committedVersion)
    return target.committedVersion === row.disk.diskVersion
      ? 'Acknowledged version on disk.'
      : 'Disk changed since the acknowledged save.';
  if (!target.submission) return 'Legacy receipt. Submitted content unconfirmed.';
  if (row.diskTextMatches)
    return 'Submitted title and text match disk. Write unconfirmed. Metadata may differ.';
  if (target.expectedVersion && row.disk.diskVersion === target.expectedVersion)
    return 'Original version still on disk. Submitted changes outstanding.';
  return 'Disk changed or the original version is unknown. Review before saving.';
}

/** Render the exact values on demand, with a compact comparison even for long manuscripts. */
function Preview({
  label,
  source,
}: {
  label: string;
  source: { title: string; content: string } | null | undefined;
}) {
  return source ? (
    <details>
      <summary>
        {label} · {source.title}
      </summary>
      <pre
        style={{
          whiteSpace: 'pre-wrap',
          overflowWrap: 'anywhere',
          maxHeight: '12rem',
          overflow: 'auto',
        }}
      >
        {source.content}
      </pre>
    </details>
  ) : (
    <div>{label} unavailable</div>
  );
}

/** Keep the exact tab references that were compared. Subsequent typing invalidates authorization. */
export function SaveBatchComparison({
  workspace,
  tabs,
  batch,
  retry,
}: {
  workspace: ProjectWorkspace;
  tabs: OpenDocumentTab[];
  batch: SaveReceipt;
  retry?: RetryBatchTarget;
}) {
  const [review, setReview] = useState<{ rows: BatchComparison[]; tabs: OpenDocumentTab[] }>();
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState('');

  /** Every recheck discards stale decisions, including after a failed disk read. */
  async function compare() {
    setBusy(true);
    setMessage('');
    setReview(undefined);
    try {
      setReview({ rows: await compareSaveBatch(workspace, batch, tabs), tabs });
    } catch (error) {
      setMessage(String(error));
    } finally {
      setBusy(false);
    }
  }

  /** A previous decision is single use. The author may compare again after any outcome. */
  async function retryOne(target: BatchTarget, tab: OpenDocumentTab) {
    if (!retry) return;
    setBusy(true);
    setReview(undefined);
    try {
      setMessage(await retry(batch, target, tab));
    } catch (error) {
      setMessage(String(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <button className="btn" disabled={busy} onClick={() => void compare()}>
        {busy ? 'Checking…' : 'Compare saved drafts'}
      </button>
      {message && <div role="status">{message}</div>}
      {review &&
        batch.targets.map((target, index) => {
          const row = review.rows[index];
          const tab = tabs.find((t) => t.id === target.id);
          const unchanged = tab === review.tabs.find((t) => t.id === target.id);
          const live = !tab
            ? 'Open the tab to review its draft.'
            : !unchanged
              ? 'Open draft changed. Compare again.'
              : !target.submission
                ? 'Open draft cannot be verified.'
                : row.liveMatches
                  ? 'Open draft matches submission.'
                  : 'Open draft differs from submission.';
          return (
            <section key={target.id} aria-label={'Compare ' + target.title}>
              <strong>{target.title}</strong>
              <div>{diskStatus(target, row)}</div>
              <div>{live}</div>
              <Preview label={'Protected generation ' + target.generation} source={row.protected} />
              <Preview label="On disk" source={row.disk} />
              <Preview label="Open draft" source={tab} />
              {retry && unchanged && canRetryBatchTarget(target, row, tab) && (
                <button className="btn" disabled={busy} onClick={() => void retryOne(target, tab)}>
                  Retry {target.title}
                </button>
              )}
            </section>
          );
        })}
    </>
  );
}
