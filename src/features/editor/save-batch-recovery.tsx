/** Restore historical Save All notices without replaying any canonical write or accepting a draft. */
import { useEffect, useState, type ReactNode } from 'react';
import { SaveBatchComparison, type RetryBatchTarget } from './save-batch-comparison';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from './multiple-document-tabs.types';
import {
  dismissSaveBatch,
  listSaveBatches,
  type SaveReceipt,
  type BatchTarget,
} from './save-batch';

/** Compare only matching identities. A missing acknowledgement never proves a write failed. */
function description(target: BatchTarget, tab?: OpenDocumentTab) {
  const version = target.committedVersion ?? target.expectedVersion;
  const result =
    target.status === 'pending' || (target.status === 'saved' && !target.committedVersion)
      ? 'unconfirmed'
      : target.status;
  if (!tab) return result + ' · open to check disk';
  if (!version || tab.diskVersion !== version) return result + ' · verify disk changes';
  if (target.warning || tab.dirty) return result + ' · check draft';
  return result;
}

/** A notice also lists targets absent from the current session, including deleted chapters. */
export function SaveBatchRecovery({
  workspace,
  tabs,
  openDocument,
  openWorld,
  retry,
  summary,
  refresh,
}: {
  retry?: RetryBatchTarget;
  summary?: ReactNode;
  refresh?: number;
  workspace: ProjectWorkspace;
  tabs: OpenDocumentTab[];
  openDocument: (story: string, document: string) => Promise<unknown>;
  openWorld: (entry: string) => Promise<unknown>;
}) {
  const [records, setRecords] = useState<SaveReceipt[]>([]);
  const [error, setError] = useState('');
  const { root_path, project_id, resolved_root } = workspace;
  useEffect(() => {
    let current = true;
    void listSaveBatches({ root_path, project_id, resolved_root })
      .then((rows) => {
        if (current) {
          setRecords(rows.records);
          if (rows.damaged)
            setError(
              'Some recovery records were unreadable. Their files are still on this device.',
            );
        }
      })
      .catch((reason) => {
        if (current) setError(String(reason));
      });
    return () => {
      current = false;
    };
  }, [root_path, project_id, resolved_root, refresh]);
  /** Dismissing a receipt is independent of restoring, saving or discarding any protected text. */
  async function review(batch: SaveReceipt) {
    try {
      await dismissSaveBatch(workspace, batch);
      setError('');
      setRecords((rows) => rows.filter((row) => row.operation !== batch.operation));
    } catch (reason) {
      setError(String(reason));
    }
  }
  if (!error && !records.length && !summary) return null;
  return (
    <div
      className="feedback-center"
      style={{ maxHeight: '34vh', overflow: 'auto', top: '58px', bottom: 'auto' }}
    >
      {summary}
      {error && (
        <div role="alert">
          Could not verify Save All history. {error}{' '}
          <button className="btn" onClick={() => setError('')}>
            Dismiss notice
          </button>
        </div>
      )}
      {records.map((batch) => (
        <section key={batch.operation + ':' + batch.revision} aria-label="Previous Save All">
          <details open={records.length === 1}>
            <summary>Review Save All from {new Date(batch.started).toLocaleString()}</summary>
            <p>Unconfirmed writes may already be on disk. Check each tab before saving.</p>
            {batch.targets.map((target) => (
              <p key={target.id}>
                {target.title} —{' '}
                {description(
                  target,
                  tabs.find((tab) => tab.id === target.id),
                )}{' '}
                <button
                  className="btn"
                  onClick={() =>
                    target.entryId
                      ? void openWorld(target.entryId)
                      : void openDocument(target.storyId!, target.documentId!)
                  }
                >
                  Open {target.title}
                </button>
              </p>
            ))}
            <SaveBatchComparison workspace={workspace} tabs={tabs} batch={batch} retry={retry} />
            <button className="btn" onClick={() => void review(batch)}>
              Mark reviewed and keep drafts
            </button>
          </details>
        </section>
      ))}
    </div>
  );
}
