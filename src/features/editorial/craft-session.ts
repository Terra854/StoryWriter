/** Read only the chosen manuscript, overlaying even empty drafts and guarding stale actions. */
import CraftWorker from './craft.worker?worker';
import type { Work } from './craft.worker';
import type { ChapterResult, CraftReport } from './craft-index';
import type { ProjectDocumentContent, ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { SearchLoadedDocument } from '../search/project-search.types';
import type { EvidenceAnchor } from '../search/story-memory.types';
import { validateStoryEvidence } from '../search/project-search.api';
import { invokeCommand } from '../../shared/api/tauriClient';

/** Identifies the current shell view without taking ownership of editor state. */
export interface CraftSources {
  workspace: ProjectWorkspace;
  storyId: string;
  loadedDocuments: SearchLoadedDocument[];
}

/** A missing result is pending. Omitted chapters retain a readable reason and no counts. */
export interface ReviewRow {
  id: string;
  title: string;
  draft?: boolean;
  result?: ChapterResult;
}

/** Stable snapshots for the React sidebar. The worker is only queried for observations at rest. */
export interface ReviewState {
  rows: ReviewRow[];
  overflow: number;
  phase: 'running' | 'stopping' | 'paused' | 'complete' | 'failed';
  report?: CraftReport;
}

const skipped = (omission: string) => ({ scenes: 0, words: 0, omission });

/** Ignore same-named chapters in other stories and any world tab using a chapter slug. */
function overlays(sources: CraftSources, id: string) {
  return sources.loadedDocuments.filter(
    (d) =>
      d.storyId === sources.storyId &&
      d.documentId === id &&
      (!d.targetType || d.targetType === 'manuscript'),
  );
}

/** Never navigate or stage questions for relocated, ambiguous or differently owned passages. */
export async function currentPassage(sources: CraftSources, anchor: EvidenceAnchor) {
  const { source } = anchor,
    { workspace, storyId } = sources;
  if (
    source.kind !== 'manuscript' ||
    source.project_id !== workspace.project_id ||
    source.story_id !== storyId ||
    workspace.documents.filter((d) => d.story_id === storyId && d.id === source.document_id)
      .length !== 1
  )
    return false;
  const tabs = overlays(sources, source.document_id);
  if (tabs.length > 1) return false;
  const checked = await validateStoryEvidence(workspace.root_path, [anchor], [], tabs);
  const result = checked.results[0],
    fresh = result?.anchor;
  return (
    checked.results.length === 1 &&
    result.status === 'current' &&
    !!fresh &&
    fresh.version === anchor.version &&
    fresh.start === anchor.start &&
    fresh.end === anchor.end &&
    fresh.quote === anchor.quote &&
    fresh.field === anchor.field &&
    fresh.source.kind === source.kind &&
    fresh.source.project_id === source.project_id &&
    fresh.source.story_id === source.story_id &&
    fresh.source.document_id === source.document_id
  );
}

/** A stop finishes only the current chapter. Discard terminates the worker and ignores late reads. */
export class CraftSession {
  private readonly worker: InstanceType<typeof CraftWorker>;
  private readonly items: ReviewRow[];
  private readonly overflow: number;
  private readonly storyName: string;
  private cursor = 0;
  // Count even empty-looking, header-only or rejected text against the cumulative read budget.
  private units = 0;
  private disposed = false;
  private stopping = false;
  private paused = false;
  private pending?: () => void;

  /** Freeze the selected catalog and open texts for this run. Later edits require a new scan. */
  constructor(
    private readonly sources: CraftSources,
    documentId: string | null,
    private readonly topic: string,
    private readonly update: (state: ReviewState) => void,
  ) {
    const { workspace, storyId } = sources;
    const matching = workspace.stories.filter((s) => s.id === storyId);
    if (matching.length !== 1 || matching[0].project_id !== workspace.project_id)
      throw new Error('No unique story.');
    this.storyName = matching[0].name;
    const docs = workspace.documents
      .filter((d) => d.story_id === storyId && (documentId === null || d.id === documentId))
      .sort((a, b) => a.display_order - b.display_order);
    if (!docs.length) throw new Error('No chapters.');
    const seen = new Set<string>(),
      duplicates = new Set<string>();
    for (const d of docs) {
      if (seen.has(d.id)) duplicates.add(d.id);
      seen.add(d.id);
    }
    this.items = docs.slice(0, 500).map((d) => ({
      id: d.id,
      title: d.title,
      result:
        !d.id || duplicates.has(d.id)
          ? skipped('Missing or duplicate chapter identity.')
          : d.kind !== 'chapter'
            ? skipped('This document is not a chapter.')
            : undefined,
    }));
    this.overflow = docs.length - this.items.length;
    this.worker = new CraftWorker();
  }

  /** Copy only the small coverage table. The source buffers stay out of React state. */
  private publish(phase: ReviewState['phase'], report?: CraftReport) {
    if (!this.disposed)
      this.update({ rows: this.items.slice(), phase, overflow: this.overflow, report });
  }

  /** One request at a time lets stop/resume preserve the worker index and exact order. */
  private send<T>(request: Work): Promise<T> {
    return new Promise((resolve, reject) => {
      this.pending = () => reject(new Error('Review discarded.'));
      this.worker.onmessage = ({ data }) => {
        this.pending = undefined;
        if (data?.failed) reject(new Error('Cannot analyze this chapter.'));
        else resolve(data);
      };
      this.worker.onerror = () => reject(new Error('The local review worker stopped.'));
      this.worker.postMessage(request);
    });
  }

  /** Prefer an unsaved empty string to any conflicting disk value. Never substitute a sibling. */
  private async next(item: ReviewRow): Promise<ReviewRow> {
    if (item.result) return item;
    const overBudget = () => ({
      ...item,
      result: skipped('This review reached its text limit. Review this chapter separately.'),
    });
    if (this.units >= 16 * 1024 * 1024) return overBudget();
    const { workspace, storyId } = this.sources;
    const drafts = overlays(this.sources, item.id);
    if (drafts.length > 1)
      return { ...item, result: skipped('Multiple open drafts share this identity.') };
    let text: string, title: string;
    if (drafts.length) {
      text = drafts[0].content;
      title = drafts[0].title;
    } else {
      if (!workspace.resolved_root)
        return { ...item, result: skipped('Reopen the project to verify its folder.') };
      try {
        const doc = await invokeCommand<ProjectDocumentContent>('read_craft_chapter', {
          path: workspace.root_path,
          project: workspace.project_id,
          resolvedRoot: workspace.resolved_root,
          story: storyId,
          id: item.id,
        });
        if (doc.document_id !== item.id || doc.story_id !== storyId)
          return { ...item, result: skipped('The returned chapter has a different owner.') };
        text = doc.content;
        title = doc.title;
      } catch {
        return {
          ...item,
          result: skipped(
            'Could not verify or read this chapter. Check the project and the 8 MiB file limit.',
          ),
        };
      }
    }
    if (this.disposed) return item;
    if (text.length > 8 * 1024 * 1024)
      return { ...item, result: skipped('Open chapter exceeds the text limit.') };
    this.units += text.length;
    if (this.units > 16 * 1024 * 1024) return overBudget();
    const result = await this.send<ChapterResult>({
      topic: this.topic,
      chapter: {
        projectId: workspace.project_id,
        storyId,
        storyName: this.storyName,
        documentId: item.id,
        title,
        text,
      },
    });
    return { ...item, title, draft: !!drafts.length, result };
  }

  /** Begin or resume from the first unvisited chapter. Completed work is never appended twice. */
  async run() {
    if (this.disposed || (!this.paused && this.cursor !== 0)) return;
    this.paused = false;
    this.stopping = false;
    this.publish('running');
    try {
      while (!this.disposed && !this.stopping && this.cursor < this.items.length) {
        const row = await this.next(this.items[this.cursor]);
        if (this.disposed) return;
        this.items[this.cursor++] = row;
        this.publish(this.stopping ? 'stopping' : 'running');
      }
      if (this.disposed) return;
      const report = await this.send<CraftReport>({ report: true });
      this.paused = this.cursor < this.items.length;
      this.publish(this.paused ? 'paused' : 'complete', report);
      if (!this.paused) this.dispose();
    } catch {
      this.publish('failed');
      this.dispose();
    }
  }

  /** A native read may still be in flight. All later chapters remain pending. */
  stop() {
    this.stopping = true;
    this.publish('stopping');
  }

  /** Ignore pending UI callbacks and release the private index on restart, close or owner change. */
  dispose() {
    if (this.disposed) return;
    this.disposed = true;
    this.worker.terminate();
    this.pending?.();
  }
}
