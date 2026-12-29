/** Typed, local-only guide management. Requests to a model carry IDs and a version only. */
import { invokeCommand } from '../../../shared/api/tauriClient';
import type { OpenDocumentTab } from '../../editor/multiple-document-tabs.types';
import type { ProjectWorkspace } from '../../workspace/projectWorkspace.types';

/** Author-selected entries for a single reviewed request. Never restore these from a session. */
export interface WritingGuideSelection {
  version: string;
  ids: string[];
}

/** Separate narrator defaults from speech conventions and a specific writing task. */
export const guideKinds = {
  style: 'Project style',
  narrator: 'Narrator preferences',
  voice: 'Character dialogue',
  preset: 'Writing preset',
  constraint: 'Constraint',
  passage: 'Example passage',
};

/** Local textarea offsets refer to a specific pair of saved chapter files. */
export interface Reference {
  story_id: string;
  document_id: string;
  disk_version: string;
  start: number;
  end: number;
}

/** A manuscript reference holds no duplicated prose. */
export interface Guide {
  id: string;
  kind: keyof typeof guideKinds;
  name: string;
  subject: string;
  instructions: string;
  reference: Reference | null;
  updated_at: string;
}

/** An absent preview quote means its chapter changed or became unavailable. */
export interface Library {
  version: string;
  guides: Guide[];
  examples: Record<string, string>;
}

/** Keep saved source text in the local range picker only. */
export interface Passage {
  content: string;
  disk_version: string;
}

/** Match the composite identity, including when two stories use the same chapter ID. */
export function sourceChanged(
  ref: Pick<Reference, 'story_id' | 'document_id'> & { disk_version?: string },
  tabs: readonly OpenDocumentTab[],
) {
  return tabs.some(
    (tab) =>
      tab.kind === 'manuscript' &&
      tab.storyId === ref.story_id &&
      tab.documentId === ref.document_id &&
      (tab.dirty || tab.saving || (ref.disk_version && tab.diskVersion !== ref.disk_version)),
  );
}

/** Resolve the physical owner once per operation using the native identity from project open. */
function owner(workspace: ProjectWorkspace) {
  return {
    project_path: workspace.root_path,
    project_id: workspace.project_id,
    resolved_root: workspace.resolved_root,
  };
}

/** Opening the picker reads the optional file without writing any default directions. */
export function readLibrary(workspace: ProjectWorkspace) {
  return invokeCommand<Library>('read_writing_guides', { request: owner(workspace) });
}

/** A conflict leaves the author's draft in place for review. */
export function updateLibrary(
  workspace: ProjectWorkspace,
  version: string,
  change: { action: 'save'; guide: Guide } | { action: 'delete'; id: string },
) {
  return invokeCommand<Library>('save_writing_guides', {
    request: { owner: owner(workspace), version, change },
  });
}

/** No arbitrary paths or renderer-provided text enter passage storage. */
export function readPassage(workspace: ProjectWorkspace, story_id: string, document_id: string) {
  return invokeCommand<Passage>('read_guide_passage', {
    request: { owner: owner(workspace), story_id, document_id },
  });
}
/** An author must name and describe every entry before saving it. */
export const newGuide: Guide = {
  id: '',
  kind: 'style',
  name: '',
  subject: '',
  instructions: '',
  reference: null,
  updated_at: '',
};

/** Keep display-only chapter names and source coordinates out of model instructions. */
export function provenance(workspace: ProjectWorkspace, reference: Reference) {
  const story = workspace.stories.find((s) => s.id === reference.story_id);
  const chapter = workspace.documents.find(
    (d) => d.story_id === reference.story_id && d.id === reference.document_id,
  );
  return [
    story?.name ?? reference.story_id,
    chapter?.title ?? reference.document_id,
    `Range ${reference.start}–${reference.end}`,
  ].join(' · ');
}
