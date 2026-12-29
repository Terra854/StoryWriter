/**
 * Renders the Revision history interface for the revisions feature. Components here translate
 * props and store state into author-facing controls.
 */
import { useEffect, useMemo, useRef, useState } from 'react';

import { formatRecoverableError } from '../workspace/error-recovery.store';
import { workspaceEmptyState } from '../workspace/empty-states.store';

import {
  listRevisions,
  previewRevision,
  restoreRevision,
  repairRevisionHistory,
  summarizeRevisionAttribution,
} from './revision-history.api';
import {
  revisionAttributionFromRevisions,
  revisionAgeLabel,
  revisionSourceClass,
  revisionSourceLabel,
} from './revision-history.store';
import type {
  PreviewRevisionResult,
  RevisionAttributionResult,
  RevisionRecord,
  RevisionOwner,
  RevisionTarget,
} from './revision-history.types';

/**
 * Describes the Revision History View Props shape used by the Revision history workflow.
 */
interface RevisionHistoryViewProps {
  owner: RevisionOwner;
  diskVersion?: string | null;
  onWorldRestored?: (
    details: import('../world/edit-world-entries.types').WorldEntryDetails,
  ) => void;
  projectPath: string;
  target: RevisionTarget | null;
  dirty: boolean;
  currentContent: string;
  onPreviewRevisionDiff?: (
    preview: PreviewRevisionResult,
    currentContent: string,
  ) => boolean | void;
}

/**
 * Renders or coordinates Revision History View for the Revision history UI flow.
 */
export function RevisionHistoryView({
  owner,
  projectPath,
  target,
  dirty,
  currentContent,
  onPreviewRevisionDiff,
  diskVersion,
  onWorldRestored,
}: RevisionHistoryViewProps) {
  const [worldPreview, setWorldPreview] = useState<PreviewRevisionResult | null>(null);
  const [restoring, setRestoring] = useState(false);
  const [damaged, setDamaged] = useState<{ lines: number[]; version: string } | null>(null);
  const [archive, setArchive] = useState<{ projectPath: string; path: string } | null>(null);
  const [repairing, setRepairing] = useState(false);
  const [refresh, setRefresh] = useState(0);
  const previewGeneration = useRef({ value: 0 });
  const [loading, setLoading] = useState(false);
  const [revisions, setRevisions] = useState<RevisionRecord[]>([]);
  const [attribution, setAttribution] = useState<RevisionAttributionResult | null>(null);
  const [previewedRevisionId, setPreviewedRevisionId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const targetKey = useMemo(() => {
    if (!target) return 'none';
    return [
      target.targetType,
      target.storyId ?? '',
      target.documentId ?? '',
      target.entryId ?? '',
    ].join(':');
  }, [target]);

  useEffect(() => {
    let cancelled = false;
    const generation = previewGeneration.current;

    const loadHistory = async () => {
      setPreviewedRevisionId(null);
      setDamaged(null);
      setWorldPreview(null);
      setError(null);

      if (!projectPath || !target) {
        setRevisions([]);
        setAttribution(null);
        return;
      }

      setLoading(true);
      try {
        const result = await listRevisions(projectPath, target);
        const nextAttribution = await summarizeRevisionAttribution(projectPath, target).catch(() =>
          revisionAttributionFromRevisions(result.revisions),
        );
        if (!cancelled) {
          setRevisions(result.revisions);
          if (result.damaged_lines?.length && result.manifest_version) {
            setDamaged({ lines: result.damaged_lines, version: result.manifest_version });
          }
          setAttribution(nextAttribution);
        }
      } catch (err: unknown) {
        if (!cancelled) {
          setRevisions([]);
          setAttribution(null);
          setError(
            formatRecoverableError({
              error: err,
              fallbackMessage: 'Could not load revision history.',
              fallbackRecovery: ['Try reopening the document or refreshing the project.'],
            }),
          );
        }
      } finally {
        if (!cancelled) setLoading(false);
      }
    };

    void Promise.resolve().then(loadHistory);

    return () => {
      cancelled = true;
      generation.value++;
    };
  }, [projectPath, owner.project_id, owner.resolved_root, target, targetKey, diskVersion, refresh]);

  // Keep the original manifest independently readable, even when the malformed row is last.
  const repairHistory = async () => {
    if (!damaged || repairing) return;
    setRepairing(true);
    try {
      const path = await repairRevisionHistory(projectPath, damaged.version, owner);
      setArchive({ projectPath, path });
      setRefresh((r) => r + 1);
    } catch (err: unknown) {
      setError(String(err));
    } finally {
      setRepairing(false);
    }
  };

  const openPreview = async (revision: RevisionRecord) => {
    const generation = previewGeneration.current;
    const request = ++generation.value;
    try {
      setError(null);
      setWorldPreview(null);
      const result = await previewRevision(projectPath, revision.id, owner);
      if (generation.value !== request) return;
      if (
        result.revision.id !== revision.id ||
        result.revision.target_id !== revision.target_id ||
        result.revision.integrity !== revision.integrity ||
        !result.preview_token ||
        result.revision.target_type !== target?.targetType ||
        (target.targetType === 'manuscript'
          ? result.revision.document_id !== target.documentId ||
            result.revision.story_id !== target.storyId
          : result.revision.entry_id !== target.entryId)
      ) {
        throw new Error('History changed. Refresh revisions before previewing.');
      }
      if (result.revision.target_type === 'world_entry') {
        setWorldPreview(result);
        setPreviewedRevisionId(result.revision.id);
        return;
      }
      const staged = onPreviewRevisionDiff?.(result, currentContent);
      setPreviewedRevisionId(staged === false ? null : result.revision.id);
    } catch (err: unknown) {
      if (generation.value !== request) return;
      setError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Could not preview this revision.',
          fallbackRecovery: ['Try another revision or reopen the document.'],
        }),
      );
    }
  };
  // Notes and structured files belong to the same undo step. An inline text diff cannot restore facts.
  const restoreWorld = async () => {
    if (
      dirty ||
      restoring ||
      !diskVersion ||
      !onWorldRestored ||
      !worldPreview ||
      !target?.entryId ||
      worldPreview.revision.entry_id !== target.entryId
    )
      return;
    setRestoring(true);
    try {
      const result = await restoreRevision(projectPath, {
        owner,
        previewToken: worldPreview.preview_token,
        revisionId: worldPreview.revision.id,
        expectedCurrentContent: currentContent,
        expectedDiskVersion: diskVersion,
      });
      if (!result.restored_world_entry || result.restored_world_entry.entry.id !== target.entryId)
        throw new Error('Entry changed. Refresh revision history.');
      setWorldPreview(null);
      onWorldRestored(result.restored_world_entry);
    } catch (err: unknown) {
      setError(String(err));
    } finally {
      setRestoring(false);
    }
  };
  const emptyRevisions = workspaceEmptyState('revisions');

  return (
    <aside
      className="sidebar mode-aside revision-history-panel"
      aria-label="Revision history panel"
    >
      <div className="ctx-head">
        <div>
          <h3>Revisions</h3>
          <div className="ctx-sub">{target?.title ?? 'No document open'}</div>
        </div>
      </div>
      <div className="ctx-body">
        {!target && (
          <div className="empty-mode compact revision-empty">
            <div>
              <strong>No document selected</strong>
              <p>Open a manuscript or world entry to view saved revisions.</p>
            </div>
          </div>
        )}
        {target && dirty && (
          <div className="audit-note revision-warning">
            <strong>Unsaved changes</strong>
            <span>Revision previews compare against the current unsaved editor text.</span>
          </div>
        )}
        {error && (
          <div role="alert" className="world-entry-error">
            {error}{' '}
            <button type="button" className="rev-act" onClick={() => setRefresh((r) => r + 1)}>
              Refresh history
            </button>
          </div>
        )}
        {damaged && (
          <div className="audit-note revision-warning" role="alert">
            <strong>Some revision records could not be read</strong>
            <p>
              The project history has damaged or ambiguous records on lines{' '}
              {damaged.lines.join(', ')}. Healthy records remain available.
            </p>
            <p>
              Repair saves the complete original index in <code>revisions/repair</code> and removes
              only unreadable or ambiguous rows from the working index. Snapshot files stay in
              place.
            </p>
            <button
              className="rev-act"
              type="button"
              disabled={repairing}
              onClick={() => void repairHistory()}
            >
              Preserve original and repair history
            </button>
          </div>
        )}
        {archive?.projectPath === projectPath && (
          <p role="status" style={{ overflowWrap: 'anywhere' }}>
            Original history preserved at {archive.path}
          </p>
        )}
        {target?.targetType === 'manuscript' && (
          <p className="ctx-sub">
            Manuscript revisions restore text only. The current title stays unchanged. Review the
            changes inline before accepting.
          </p>
        )}
        {worldPreview &&
          target?.targetType === 'world_entry' &&
          worldPreview.revision.entry_id === target.entryId && (
            <div className="audit-note" aria-label="World revision preview">
              <strong>
                {worldPreview.world_snapshot
                  ? 'Complete world entry'
                  : 'Legacy revision · Notes only'}
              </strong>
              <p>
                {worldPreview.world_snapshot
                  ? 'Restores notes, metadata and facts together.'
                  : 'Metadata and facts will stay unchanged.'}
              </p>
              <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
                {worldPreview.content || 'No notes'}
              </pre>
              {worldPreview.world_snapshot && (
                <details>
                  <summary>Inspect metadata and facts</summary>
                  <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
                    {worldPreview.world_snapshot.metadata}
                    {'\n'}
                    {worldPreview.world_snapshot.raw_facts || 'No facts'}
                  </pre>
                </details>
              )}
              <button
                type="button"
                className="rev-act"
                disabled={dirty || restoring || !diskVersion || !onWorldRestored}
                onClick={() => void restoreWorld()}
              >
                {worldPreview.world_snapshot ? 'Restore complete entry' : 'Restore notes only'}
              </button>
              <button
                type="button"
                className="rev-act"
                disabled={restoring}
                onClick={() => setWorldPreview(null)}
              >
                Cancel
              </button>
            </div>
          )}
        {loading && <p className="audit-empty revision-empty">Loading revision history...</p>}
        {!loading && target && attribution && revisions.length > 0 && (
          <div className="revision-attribution-card">
            <strong>{attribution.trust_summary}</strong>
            <div className="revision-attribution-chips">
              {attribution.counts
                .filter((count) => count.count > 0)
                .map((count) => (
                  <span
                    key={count.source}
                    className={'revision-attribution-chip who-' + revisionSourceClass(count.source)}
                  >
                    {count.label} {count.count}
                  </span>
                ))}
            </div>
          </div>
        )}
        {!loading && target && revisions.length === 0 && (
          <div className="empty-mode compact revision-empty">
            <div>
              <strong>{emptyRevisions.title}</strong>
              <p>{emptyRevisions.message}</p>
            </div>
          </div>
        )}
        {!loading && revisions.length > 0 && (
          <div className="rev-list">
            {revisions.map((revision, index) => (
              <div
                key={revision.id}
                className={'rev-row' + (previewedRevisionId === revision.id ? ' current' : '')}
              >
                <div className="rev-rail">
                  <span className={'rev-dot who-' + revisionSourceClass(revision.source)} />
                  {index < revisions.length - 1 && <span className="rev-line" />}
                </div>
                <div className="rev-body">
                  <div className="rev-head">
                    <span className={'rev-who who-' + revisionSourceClass(revision.source)}>
                      {revisionSourceLabel(revision.source)}
                    </span>
                    <span className="rev-file">{revision.word_count} words</span>
                    <span className="rev-ts">{revisionAgeLabel(revision.created_at)}</span>
                  </div>
                  <div className="ctx-sub">
                    {revision.integrity
                      ? previewedRevisionId === revision.id
                        ? 'Integrity verified'
                        : 'Integrity checked on preview'
                      : 'Unverified legacy revision'}
                  </div>
                  <div className="rev-summary">{revision.summary || 'Saved document state'}</div>
                  <div className="rev-stats">
                    <button className="rev-act" type="button" onClick={() => openPreview(revision)}>
                      Preview
                    </button>
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </aside>
  );
}
