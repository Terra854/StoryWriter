/**
 * Renders the Revision history interface for the revisions feature. Components here translate
 * props and store state into author-facing controls.
 */
import { useEffect, useMemo, useState } from 'react';

import { formatRecoverableError } from '../workspace/error-recovery.store';
import { workspaceEmptyState } from '../workspace/empty-states.store';

import {
  listRevisions,
  previewRevision,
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
  RevisionTarget,
} from './revision-history.types';

/**
 * Describes the Revision History View Props shape used by the Revision history workflow.
 */
interface RevisionHistoryViewProps {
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
  projectPath,
  target,
  dirty,
  currentContent,
  onPreviewRevisionDiff,
}: RevisionHistoryViewProps) {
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

    const loadHistory = async () => {
      setPreviewedRevisionId(null);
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
    };
  }, [projectPath, target, targetKey]);

  const openPreview = async (revision: RevisionRecord) => {
    try {
      setError(null);
      const result = await previewRevision(projectPath, revision.id);
      const staged = onPreviewRevisionDiff?.(result, currentContent);
      setPreviewedRevisionId(staged === false ? null : result.revision.id);
    } catch (err: unknown) {
      setError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Could not preview this revision.',
          fallbackRecovery: ['Try another revision or reopen the document.'],
        }),
      );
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
        {error && <div className="world-entry-error">{error}</div>}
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
