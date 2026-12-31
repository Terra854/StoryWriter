/** The private editorial sidecar has one versioned command boundary for all review panels. */
import { useCallback, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ContinuityIssueState } from '../continuity/continuity-audit.types';
import type { EvidenceAnchor, SourceDependency } from '../search/story-memory.types';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { useDraftSession } from '../workspace/private-drafts';

/** One local observation, reader comment or independently managed revision task. */
export interface ReviewItem {
  id: string;
  kind: 'annotation' | 'task' | 'feedback';
  annotation_type: 'highlight' | 'bookmark' | 'note' | 'comment' | null;
  story_id: string;
  document_id: string | null;
  anchor: EvidenceAnchor | null;
  evidence: EvidenceAnchor[];
  dependencies: SourceDependency[];
  title: string;
  body: string;
  status: 'open' | 'in_progress' | 'resolved' | 'dismissed' | 'done' | 'deferred' | 'reopened';
  priority: 'low' | 'normal' | 'high';
  category: string;
  due_date: string | null;
  pass_id: string | null;
  origin: string;
  origin_key: string | null;
  reviewer: string;
  provenance: string;
  source_date: string | null;
  source_quote: string;
  created_at: string;
  updated_at: string;
}

/** A pass belongs to one story. Linked work, not the pass label, determines its counts. */
export interface ReviewPass {
  id: string;
  story_id: string;
  name: string;
  kind: string;
  description: string;
  due_date: string | null;
  status: 'planned' | 'active' | 'paused' | 'complete' | 'archived';
  created_at: string;
  updated_at: string;
}

/** The full open draft is transient. The native service constructs the persisted anchor. */
export interface ReviewTarget {
  story_id: string;
  document_id: string;
  disk_version: string;
  start: number;
  end: number;
  quote: string;
  content?: string | null;
}

/** Prior audit plans are visible for deliberate import, not silently added to the work list. */
export interface ReviewData {
  version: string;
  items: ReviewItem[];
  passes: ReviewPass[];
  planned_revisions: ContinuityIssueState[];
  planned_warning: string | null;
}

/** Every request uses the version visible when its review action was prepared. */
export type ReviewChange =
  | { action: 'save_item'; item: ReviewItem; target?: ReviewTarget | null }
  | { action: 'save_items'; entries: { item: ReviewItem; target?: ReviewTarget | null }[] }
  | { action: 'delete_item' | 'delete_pass'; id: string }
  | { action: 'save_pass'; pass: ReviewPass }
  | {
      action: 'import_plan';
      plan_key: string;
      story_id: string;
      title: string;
      body: string;
      pass_id?: string | null;
    }
  | { action: 'import_feedback'; import: import('../feedback/types').FeedbackImport };

/** Shared shell state. An unsuccessful save never claims the panel draft was committed. */
export interface ReviewLibrary {
  data: ReviewData | null;
  busy: boolean;
  error: string | null;
  refresh: () => void;
  save: (change: ReviewChange) => Promise<boolean>;
  /** Retire the exact submitted draft even if its panel unmounted before native acknowledgement. */
  saveDraft?: (change: ReviewChange, committed: () => void) => Promise<boolean>;
}

/** Let native storage allocate identities and timestamps only after successful validation. */
export function newReviewItem(storyId: string, kind: ReviewItem['kind']): ReviewItem {
  return {
    id: '',
    kind,
    story_id: storyId,
    document_id: null,
    anchor: null,
    annotation_type: kind === 'annotation' ? 'note' : null,
    evidence: [],
    dependencies: [],
    title: '',
    body: '',
    status: 'open',
    priority: 'normal',
    category: '',
    due_date: null,
    pass_id: null,
    origin: 'author',
    origin_key: null,
    reviewer: '',
    provenance: '',
    source_date: null,
    source_quote: '',
    created_at: '',
    updated_at: '',
  };
}

/** Deferred and reopened work still counts as outstanding, including when filtered out. */
export function isReviewClosed(item: ReviewItem) {
  return ['done', 'resolved', 'dismissed'].includes(item.status);
}

type Snapshot = Pick<ReviewLibrary, 'busy' | 'data' | 'error'> & { owner: object | null };

/** Do not mistake a missing or incompatible native response for an empty notebook. */
function checkSnapshot(data: ReviewData) {
  if (
    !data?.version ||
    !Array.isArray(data.items) ||
    !Array.isArray(data.passes) ||
    !Array.isArray(data.planned_revisions)
  )
    throw new Error('Unreadable notebook response');
}

/** Share a single native snapshot while the sidebar is open. Do not reuse an earlier
 * panel's data, callback or in-flight write across a close, move or project switch. */
export function useReviewLibrary(
  workspace: ProjectWorkspace | null | undefined,
  enabled = true,
): ReviewLibrary {
  const session = useDraftSession();
  const path = workspace?.root_path;
  const resolved = workspace?.resolved_root;
  const project = workspace?.project_id;
  const owner = useMemo(
    () =>
      enabled && path && project
        ? { project_path: path, resolved_root: resolved || path, project_id: project }
        : null,
    [enabled, path, resolved, project],
  );
  const [snapshot, setSnapshot] = useState<Snapshot>({
    owner: null,
    data: null,
    busy: false,
    error: null,
  });
  // A synchronous reservation blocks double clicks before React publishes disabled controls.
  const latest = useRef<Snapshot>(snapshot);
  const publish = useCallback((value: Snapshot) => {
    latest.current = value;
    setSnapshot(value);
  }, []);
  const refresh = useCallback(() => {
    if (!owner || latest.current.owner !== owner || latest.current.busy) return;
    const request = { ...latest.current, busy: true, error: null };
    publish(request);
    void invokeCommand<ReviewData>('read_editorial', { owner })
      .then((data) => {
        checkSnapshot(data);
        if (latest.current === request) publish({ owner, data, busy: false, error: null });
      })
      .catch(() => {
        if (latest.current === request)
          publish({
            ...request,
            busy: false,
            error: 'Could not read the review notebook. Check the project folder and refresh.',
          });
      });
  }, [owner, publish]);
  useLayoutEffect(() => {
    latest.current = { owner, data: null, busy: false, error: null };
    if (owner) refresh();
    else publish(latest.current);
    return () => {
      latest.current = { owner: null, data: null, busy: false, error: null };
    };
  }, [owner, publish, refresh]);
  const save = useCallback(
    async (change: ReviewChange, committed?: () => void) => {
      if (
        !owner ||
        snapshot.owner !== owner ||
        !snapshot.data ||
        snapshot.busy ||
        latest.current !== snapshot
      )
        return false;
      const request = { ...snapshot, busy: true, error: null };
      const finish = session.beginWrite();
      publish(request);
      try {
        const data = await invokeCommand<ReviewData>('update_editorial', {
          request: { owner, version: snapshot.data.version, change },
        });
        checkSnapshot(data);
        // The project-local receipt only clears this version's parked form. Never publish
        // the old library snapshot into a different activity or project.
        committed?.();
        if (latest.current !== request) return false;
        publish({ owner, data, busy: false, error: null });
        return true;
      } catch (reason) {
        if (latest.current === request) {
          const message = String(reason);
          const error = /duplicate|already (exists|imported|added)/i.test(message)
            ? 'This source is already in the notebook. Refresh to find the existing item.'
            : /version|changed|stale|conflict/i.test(message)
              ? 'The notebook or source changed. Refresh and review the latest version before saving.'
              : 'Could not save this change. Check the fields and project folder, then retry.';
          publish({ ...snapshot, busy: false, error });
        }
        return false;
      } finally {
        finish();
      }
    },
    [owner, snapshot, publish, session],
  );
  const current = snapshot.owner === owner ? snapshot : { data: null, busy: !!owner, error: null };
  return { data: current.data, busy: current.busy, error: current.error, refresh, save, saveDraft: save };
}
