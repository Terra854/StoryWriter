/** Review bounded pages of saved usage without sending prose outside the local project. */
import { useEffect, useRef, useState } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import { getWorkspaceSummary } from '../workspace/projectWorkspace.api';
import type { ProjectDocumentContent, ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { SearchLoadedDocument } from '../search/project-search.types';
import type { EvidenceAnchor } from '../search/story-memory.types';
import { currentPassage } from '../editorial/craft-session';
import { usageCatalog, type UsageHit, type UsageReport } from './world-usage-index';
import UsageWorker from './world-usage.worker?worker';
import './world-library.css';

/** The shell owns tab overlays and final verified evidence navigation. */
interface Props {
  workspace: ProjectWorkspace;
  entryId: string;
  loadedDocuments?: SearchLoadedDocument[];
  onOpen: (anchor: EvidenceAnchor) => Promise<boolean>;
}
/** A page is valid only for the original immutable workspace snapshot. */
interface Page {
  workspace: ProjectWorkspace;
  offset: number;
  scanned: number;
  skipped: string[];
  report: UsageReport;
}
const pageSize = 8;
const changed =
  'This source or its names and links changed. Refresh usage before opening the passage.';

/** Require the original project folder and saved chapter ID, even for identically named chapters. */
async function readChapter(workspace: ProjectWorkspace, story: string, id: string) {
  if (!workspace.resolved_root) throw new Error(changed);
  const chapter = await invokeCommand<ProjectDocumentContent>('read_craft_chapter', {
    path: workspace.root_path,
    project: workspace.project_id,
    resolvedRoot: workspace.resolved_root,
    story,
    id,
  });
  if (
    chapter.story_id !== story ||
    chapter.document_id !== id ||
    !chapter.disk_version ||
    chapter.content.length > 1_100_000 ||
    (chapter.entity_links?.length ?? 0) > 2000
  )
    throw new Error(changed);
  return chapter;
}

/** Metadata can reassign an occurrence or introduce an alias tie without changing a word of prose. */
async function usageIsCurrent(props: Props, hit: UsageHit) {
  const { workspace, entryId, loadedDocuments = [] } = props;
  const { source } = hit.anchor;
  if (
    !source.story_id ||
    source.project_id !== workspace.project_id ||
    source.kind !== 'manuscript'
  )
    return false;
  const fresh = await getWorkspaceSummary(workspace.root_path);
  if (
    !workspace.resolved_root ||
    fresh.project_id !== workspace.project_id ||
    fresh.resolved_root !== workspace.resolved_root ||
    JSON.stringify(usageCatalog(fresh, entryId)) !==
      JSON.stringify(usageCatalog(workspace, entryId))
  )
    return false;
  const chapter = await readChapter(workspace, source.story_id, source.document_id);
  if (chapter.disk_version !== hit.diskVersion) return false;
  return currentPassage(
    { workspace: fresh, storyId: source.story_id, loadedDocuments },
    hit.anchor,
  );
}

/** Stop work promptly, including while an expensive chapter scan runs in the worker. */
function scan(
  worker: InstanceType<typeof UsageWorker>,
  chapter: ProjectDocumentContent,
  storyName: string | null,
  signal: InstanceType<typeof globalThis.AbortSignal>,
) {
  return new Promise<UsageReport | null>((resolve, reject) => {
    const abort = () => resolve(null);
    signal.addEventListener('abort', abort, { once: true });
    worker.onmessage = ({ data }) => {
      signal.removeEventListener('abort', abort);
      resolve(data);
    };
    worker.onerror = () => {
      signal.removeEventListener('abort', abort);
      reject(new Error('Usage scan could not finish. Try again.'));
    };
    worker.postMessage({ chapter, storyName });
  });
}

/** Report omissions and ambiguous names separately, never as inferred usage or a complete zero count. */
export function WorldUsage(props: Props) {
  const { workspace, entryId, onOpen } = props;
  const [result, setResult] = useState<Page | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const active = useRef<InstanceType<typeof globalThis.AbortController> | null>(null);
  const page = result?.workspace === workspace ? result : null;
  // Never display or act on a snapshot from a previous workspace or entry.
  const [owner, setOwner] = useState({ workspace, entryId });
  if (owner.workspace !== workspace || owner.entryId !== entryId) {
    setOwner({ workspace, entryId });
    setBusy(false);
    setError('');
    setResult(null);
  }
  useEffect(() => () => active.current?.abort(), [workspace, entryId]);

  /** Process only the requested page. A failed read never substitutes another story's document. */
  async function review(offset: number) {
    active.current?.abort();
    const action = new globalThis.AbortController();
    active.current = action;
    setBusy(true);
    setError('');
    setResult(null);
    const report: UsageReport = { hits: [], explicit: 0, inferred: 0, ambiguous: 0, unresolved: 0 };
    const skipped: string[] = [];
    let scanned = 0;
    let worker: InstanceType<typeof UsageWorker> | undefined;
    try {
      const catalog = usageCatalog(workspace, entryId);
      worker = new UsageWorker();
      const local = worker;
      action.signal.addEventListener('abort', () => local.terminate(), { once: true });
      worker.postMessage({ catalog, entryId });
      for (const row of workspace.documents.slice(offset, offset + pageSize)) {
        if (action.signal.aborted) return;
        const story =
          workspace.stories.find((item) => item.id === row.story_id)?.name ?? row.story_id;
        const chapter = await readChapter(workspace, row.story_id, row.id).catch(() => null);
        if (action.signal.aborted) return;
        const item = chapter && (await scan(worker, chapter, story, action.signal));
        if (!item) {
          skipped.push(story + ' / ' + row.title);
          continue;
        }
        report.hits.push(...item.hits);
        report.explicit += item.explicit;
        report.inferred += item.inferred;
        report.ambiguous += item.ambiguous;
        report.unresolved += item.unresolved;
        scanned++;
      }
      if (!action.signal.aborted) setResult({ workspace, offset, scanned, skipped, report });
    } catch (reason) {
      if (!action.signal.aborted)
        setError(reason instanceof Error ? reason.message : 'Usage could not be checked.');
    } finally {
      worker?.terminate();
      if (!action.signal.aborted) setBusy(false);
    }
  }

  /** Keep the verified jump behind the same stale-source guard as project search. */
  async function open(hit: UsageHit) {
    const action = new globalThis.AbortController();
    active.current = action;
    setBusy(true);
    setError('');
    try {
      if (!(await usageIsCurrent(props, hit))) throw new Error(changed);
      if (!action.signal.aborted && !(await onOpen(hit.anchor))) throw new Error(changed);
    } catch {
      if (!action.signal.aborted) setError(changed);
    } finally {
      if (!action.signal.aborted) setBusy(false);
    }
  }
  const total = workspace.documents.length;
  if (!total) return <p>No manuscript chapters in this project.</p>;
  if (!workspace.resolved_root)
    return <p>Reopen this project to verify its folder before checking usage.</p>;
  return (
    <div className="world-usage">
      <p>
        Saved chapters only. Unsaved drafts are excluded. Inferred names and aliases are
        suggestions, not confirmed links.
      </p>
      <div className="world-paging">
        <button type="button" disabled={busy} onClick={() => void review(page?.offset ?? 0)}>
          {page ? 'Refresh usage' : 'Check usage'}
        </button>
        {busy && (
          <button
            type="button"
            onClick={() => {
              active.current?.abort();
              setBusy(false);
            }}
          >
            Cancel check
          </button>
        )}
      </div>
      {busy && <p role="status">Checking saved references…</p>}
      {error && <p role="alert">{error}</p>}
      {page && (
        <>
          <p role="status">
            Chapters {page.offset + 1}–{Math.min(total, page.offset + pageSize)} of {total} ·{' '}
            {page.scanned} checked on this page · {page.report.explicit} explicit ·{' '}
            {page.report.inferred} inferred · {page.report.ambiguous} ambiguous ·{' '}
            {page.report.unresolved} unresolved links
          </p>
          {!!page.skipped.length && (
            <p>
              Incomplete coverage. Unreadable, unverified or over limit (1.1M characters or 2,000
              links) — {page.skipped.join(', ')}.
            </p>
          )}
          {page.report.hits.length < page.report.explicit + page.report.inferred && (
            <p>Showing up to eight passages per chapter with quotes up to 512 characters.</p>
          )}
          {page.report.hits.map((hit) => (
            <button
              className="world-usage-hit"
              key={JSON.stringify([hit.anchor.source, hit.anchor.start])}
              type="button"
              disabled={busy}
              onClick={() => void open(hit)}
            >
              <strong>
                {hit.explicit ? 'Explicit' : 'Inferred'} · {hit.anchor.story_name} /{' '}
                {hit.anchor.title}
              </strong>
              <span>
                {hit.anchor.before}
                <mark>{hit.anchor.quote}</mark>
                {hit.anchor.after}
              </span>
            </button>
          ))}
          {total > pageSize && (
            <div className="world-paging">
              <button
                type="button"
                disabled={busy || page.offset === 0}
                onClick={() => void review(page.offset - pageSize)}
              >
                Previous chapters
              </button>
              <button
                type="button"
                disabled={busy || page.offset + pageSize >= total}
                onClick={() => void review(page.offset + pageSize)}
              >
                Next chapters
              </button>
            </div>
          )}
        </>
      )}
    </div>
  );
}
