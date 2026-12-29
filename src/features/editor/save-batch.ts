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

type Scope = Pick<ProjectWorkspace, 'root_path' | 'project_id' | 'resolved_root'>;
type Outcome = { id: string; status: Exclude<BatchTarget['status'], 'pending'>; reason?: string };

/** Restrict the IPC payload to identity and the receipt, independent of workspace size. */
function receipts(workspace: Scope, action: string, fields: Record<string, unknown> = {}) {
  return invokeCommand<{ records: SaveReceipt[]; damaged: number }>('save_batch', {
    request: {
      projectPath: workspace.root_path,
      projectId: workspace.project_id,
      resolvedRoot: workspace.resolved_root ?? workspace.root_path,
      action,
      ...fields,
    },
  });
}

/** Read once on project open. Later edits and workspace refreshes do not reopen notices. */
export function listSaveBatches(workspace: Scope) {
  return receipts(workspace, 'list');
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
  await receipts(workspace, 'begin', { batch });
  // A later successful acknowledgement can also cover a transient receipt storage failure.
  async function publish() {
    const revision = batch.revision + 1;
    await receipts(scope, 'update', { batch: { ...batch, revision } });
    batch.revision = revision;
  }
  return {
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
