/** Build a bounded, qualified story request. Raw prose is sent only to this local command. */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { SearchLoadedDocument } from '../search/project-search.types';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/** The public proof may include only some scenes, even though these checks use whole chapters. */
export interface CompileScope {
  chapterIds: readonly string[];
  sceneSubsets: boolean;
}

/** Omitted rows never contribute a zero to a story average or imply that the chapter is empty. */
export type MetricRow = { id: string } & (
  | { omission: string }
  | {
      status: string;
      words: number;
      scenes: number;
      open: boolean;
      changed: boolean;
      visible?: boolean;
      markers?: number;
      warnings?: string[];
      projection_error?: string;
    }
);

/** The revision manifest is independent of current text and may be missing or damaged. */
export interface MetricReport {
  rows: MetricRow[];
  catalog_changed: boolean;
  activity:
    | { unavailable: string }
    | { total: number; manual: number; autosave: number; chapters: number; damaged: number };
}

/** Retain references to open text so a change invalidates the snapshot, even without a save. */
interface Source {
  id: string;
  title: string;
  updated: string;
  status: string;
  saved: string | null;
  draft?: string;
  omit: boolean;
}

/** Additional chapters beyond the scan cap are counted explicitly, without reading their text. */
export interface Scope {
  sources: Source[];
  total: number;
  invalid?: string;
}

const MIB = 1024 * 1024;

/** Resolve exact story and document IDs once. Duplicate tabs are ambiguous, including equal text. */
export function storyScope(
  workspace: ProjectWorkspace,
  storyId: string,
  loaded: readonly SearchLoadedDocument[],
  compile?: CompileScope,
): Scope {
  const owners = workspace.stories.filter((s) => s.id === storyId);
  if (owners.length !== 1 || owners[0].project_id !== workspace.project_id)
    return {
      sources: [],
      total: 0,
      invalid: 'This story no longer has a unique owner. Reopen the project.',
    };
  const docs = workspace.documents
    .filter((d) => d.story_id === storyId && d.kind === 'chapter')
    .sort((a, b) => a.display_order - b.display_order);
  const index = new Map(docs.map((d) => [d.id, d]));
  const ids = compile?.chapterIds ?? docs.map((d) => d.id);
  if (!ids.length)
    return { sources: [], total: 0, invalid: 'Choose at least one chapter to check.' };
  if (
    index.size !== docs.length ||
    new Set(ids).size !== ids.length ||
    ids.some((id) => !id || !index.has(id))
  )
    return {
      sources: [],
      total: ids.length,
      invalid: 'Chapter membership changed or is ambiguous. Refresh the story.',
    };
  const drafts = new Map<string, string | null>();
  if (!compile)
    for (const d of loaded) {
      if (d.storyId !== storyId || (d.targetType && d.targetType !== 'manuscript')) continue;
      drafts.set(d.documentId, drafts.has(d.documentId) ? null : d.content);
    }
  const sources = ids.slice(0, 500).map((id) => {
    const doc = index.get(id)!;
    const draft = drafts.get(id);
    return {
      id,
      title: doc.title,
      updated: doc.updated_at,
      status: doc.status,
      saved: doc.last_saved_at,
      omit: draft === null,
      ...(draft != null ? { draft } : {}),
    };
  });
  return { sources, total: ids.length };
}

/** Compare content by identity/value instead of serializing whole manuscripts on every keystroke. */
export function sameScope(a: Scope, b: Scope) {
  return (
    !b.invalid &&
    a.total === b.total &&
    a.sources.length === b.sources.length &&
    a.sources.every((source, i) => {
      const row = b.sources[i];
      return (
        source.id === row.id &&
        source.updated === row.updated &&
        source.status === row.status &&
        source.saved === row.saved &&
        source.draft === row.draft &&
        source.omit === row.omit &&
        source.title === row.title
      );
    })
  );
}

/** Limit the command payload before crossing the bridge. A discarded overlay is never
 * silently replaced with its saved copy. The native snapshot applies independent bounds. */
export async function readMetrics(
  workspace: ProjectWorkspace,
  storyId: string,
  scope: Scope,
  savedOnly: boolean,
) {
  let bytesLeft = 12 * MIB;
  const encoder = new globalThis.TextEncoder();
  const chapters = scope.sources.map(({ id, draft, omit }) => {
    if (omit) return { id, omit: true };
    if (savedOnly || draft === undefined) return { id };
    const limit = Math.min(bytesLeft, 2 * MIB);
    if (draft.length > limit) return { id, omit: true };
    const bytes = encoder.encode(draft).length;
    if (bytes > limit) return { id, omit: true };
    bytesLeft -= bytes;
    return { id, draft };
  });
  const report = await invokeCommand<MetricReport>('editorial_metrics', {
    request: {
      project_path: workspace.root_path,
      project_id: workspace.project_id,
      resolved_root: workspace.resolved_root || workspace.root_path,
      story_id: storyId,
      saved_only: savedOnly,
      chapters,
    },
  });
  if (
    report.rows.length !== chapters.length ||
    report.rows.some((row, index) => row.id !== chapters[index].id)
  )
    throw new Error('Incomplete story response.');
  return report;
}
