/** Device-private Save All receipts. The draft service alone retains author text. */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from './multiple-document-tabs.types';

/** A receipt identifies exactly which protected generation was submitted. */
export interface BatchTarget extends Pick<
  OpenDocumentTab,
  'id' | 'title' | 'storyId' | 'documentId' | 'entryId' | 'generation'
> {
  session: string;
  expectedVersion: string | null;
  /** Older operations have neither fingerprint. Their outcomes cannot authorize retries. */
  submission?: { text: string; draft: string };
  committedVersion: string | null;
  status: 'pending' | 'saved' | 'failed' | 'conflicted' | 'skipped';
  warning: boolean;
}

/** Increment the revision only after durable acknowledgement, including during cleanup. */
export interface SaveReceipt {
  operation: string;
  started: number;
  revision: number;
  targets: BatchTarget[];
}

/** Transient comparison data. The receipt never contains the body of a chapter or notes. */
interface Snapshot {
  id: string;
  title: string;
  content: string;
  diskVersion: string | null;
}

/** Equality of title and body on disk is independent of a durable acknowledgement. */
export interface BatchComparison {
  id: string;
  protected: Snapshot | null;
  disk: Snapshot | null;
  diskTextMatches: boolean;
  liveMatches: boolean;
}

type Scope = Pick<ProjectWorkspace, 'root_path' | 'project_id' | 'resolved_root'>;
type Outcome = { id: string; status: Exclude<BatchTarget['status'], 'pending'>; reason?: string };

/** Scope each request to the opened project. Only explicit comparisons also carry open text. */
function receipts(workspace: Scope, action: string, fields: Record<string, unknown> = {}) {
  return invokeCommand<{
    records: SaveReceipt[];
    damaged: number;
    comparisons?: BatchComparison[];
  }>('save_batch', {
    request: {
      projectPath: workspace.root_path,
      projectId: workspace.project_id,
      resolvedRoot: workspace.resolved_root ?? workspace.root_path,
      action,
      ...fields,
    },
  });
}

/** Read on project open and after a batch finishes, independently of individual edits. */
export function listSaveBatches(workspace: Scope) {
  return receipts(workspace, 'list');
}

/** Compare only affected tabs. Both prose and revision attribution remain local and transient. */
export async function compareSaveBatch(
  workspace: Scope,
  batch: SaveReceipt,
  tabs: readonly OpenDocumentTab[],
) {
  const ids = new Set(batch.targets.map((t) => t.id));
  const live = tabs
    .filter((t) => ids.has(t.id))
    .map((t) => ({
      id: t.id,
      title: t.title,
      content: t.content,
      diskVersion: t.diskVersion,
      metadataVersion: t.metadataVersion,
      factsVersion: t.factsVersion,
      revisionSource: t.revisionSource,
      revisionSummary: t.revisionSummary,
    }));
  const { comparisons } = await receipts(workspace, 'compare', { batch, live });
  if (
    !comparisons ||
    comparisons.length !== batch.targets.length ||
    comparisons.some((row, i) => row.id !== batch.targets[i].id)
  )
    throw new Error('Incomplete Save All comparison. Check the project again.');
  return comparisons;
}

/** A retry saves an already reviewed open draft. It never restores protected text implicitly. */
export function canRetryBatchTarget(
  target: BatchTarget,
  row: BatchComparison,
  tab: OpenDocumentTab | undefined,
): tab is OpenDocumentTab {
  return Boolean(
    target.submission &&
    target.expectedVersion &&
    ['pending', 'failed', 'skipped'].includes(target.status) &&
    row.id === target.id &&
    row.liveMatches &&
    !row.diskTextMatches &&
    row.disk?.id === target.id &&
    row.disk.diskVersion === target.expectedVersion &&
    tab &&
    tab.id === target.id &&
    tab.diskVersion === target.expectedVersion &&
    tab.storyId === target.storyId &&
    tab.documentId === target.documentId &&
    tab.entryId === target.entryId &&
    tab.dirty &&
    !tab.saving &&
    !tab.pendingClose,
  );
}

/** Acknowledge only the version the user saw. This never clears protected drafts. */
export function dismissSaveBatch(workspace: Scope, { operation, revision }: SaveReceipt) {
  return receipts(workspace, 'dismiss', { operation, revision });
}

/** Admit only after all checkpoints succeed. Rejection prevents the first canonical write. */
export async function beginSaveBatch(
  workspace: Scope | null,
  tabs: readonly OpenDocumentTab[],
  sessionFor: (id: string) => string,
) {
  if (!workspace) throw new Error('Reopen the project before saving.');
  const scope = workspace;
  const batch: SaveReceipt = {
    operation: window.crypto.randomUUID(),
    started: Date.now(),
    revision: 0,
    targets: tabs.map(({ id, title, storyId, documentId, entryId, generation, diskVersion }) => ({
      id,
      title,
      storyId,
      documentId,
      entryId,
      generation,
      expectedVersion: diskVersion,
      session: sessionFor(id),
      status: 'pending',
      committedVersion: null,
      warning: false,
    })),
  };
  const admitted = await receipts(workspace, 'begin', { batch });
  // Only the native reader of the protected generation can issue the fingerprints.
  const receipt = admitted.records?.find((r) => r.operation === batch.operation);
  if (receipt) batch.targets = receipt.targets;
  // A later successful acknowledgement can also cover a transient receipt storage failure.
  async function publish() {
    const revision = batch.revision + 1;
    await receipts(scope, 'update', { batch: { ...batch, revision } });
    batch.revision = revision;
  }
  return {
    operation: batch.operation,
    /** Retain only a warning flag. A backend error can contain sensitive excerpts or paths. */
    async record(row: Outcome, committedVersion?: string | null) {
      const target = batch.targets.find((t) => t.id === row.id);
      if (!target) throw new Error('Unknown Save All target.');
      target.status = row.status;
      target.committedVersion = row.status === 'saved' ? (committedVersion ?? null) : null;
      target.warning = Boolean(row.reason);
      await publish();
    },
    /** Close a clean batch or retain the exact outstanding outcomes for explicit review. */
    async finish(rows: readonly Outcome[]) {
      for (const target of batch.targets) {
        const row = rows.find((r) => r.id === target.id);
        if (!row) continue;
        if (target.status === 'pending') target.status = row.status;
        target.warning = Boolean(row.reason);
      }
      if (batch.targets.every((t) => t.status === 'saved' && t.committedVersion && !t.warning)) {
        await dismissSaveBatch(workspace, batch);
      } else {
        await publish();
      }
    },
  };
}
