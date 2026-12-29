/**
 * Wraps Tauri command calls for Rename and reorder chapters. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ProjectDocumentContent,
  ProjectWorkspace,
  WorkspaceDocument,
} from '../workspace/projectWorkspace.types';

import type { OpenDocumentTab } from './multiple-document-tabs.types';
import type {
  ChapterVersionChange,
  RenameChapterInput,
  RenameChapterResult,
  ReorderChaptersInput,
  ReorderChaptersResult,
} from './rename-and-reorder-chapters.types';

/**
 * Describes the Rename Chapter Response shape used by the Rename and reorder chapters
 * workflow.
 */
interface RenameChapterResponse {
  document: WorkspaceDocument;
  workspace: ProjectWorkspace;
  versions: ChapterVersionChange[];
  active_document: ProjectDocumentContent | null;
}

/**
 * Describes the Reorder Chapters Response shape used by the Rename and reorder chapters
 * workflow.
 */
interface ReorderChaptersResponse {
  documents: WorkspaceDocument[];
  workspace: ProjectWorkspace;
  versions: ChapterVersionChange[];
}

/** Calls the backend command that performs the rename chapter workflow. */
export async function renameChapter(
  projectPath: string,
  input: RenameChapterInput,
  workspace: ProjectWorkspace,
  tabs: OpenDocumentTab[],
): Promise<RenameChapterResult> {
  const response = await invokeCommand<RenameChapterResponse>('rename_chapter', {
    projectId: workspace.project_id,
    resolvedRoot: workspace.resolved_root,
    guards: [await chapterGuard(projectPath, workspace, tabs, input.storyId, input.documentId)],
    request: {
      project_path: projectPath,
      story_id: input.storyId,
      document_id: input.documentId,
      title: input.title,
    },
  });

  return {
    document: response.document,
    workspace: response.workspace,
    versions: response.versions,
    activeDocument: response.active_document,
  };
}

/** Calls the backend command that performs the reorder chapters workflow. */
export async function reorderChapters(
  projectPath: string,
  input: ReorderChaptersInput,
  workspace: ProjectWorkspace,
  tabs: OpenDocumentTab[],
): Promise<ReorderChaptersResult> {
  const response = await invokeCommand<ReorderChaptersResponse>('reorder_chapters', {
    projectId: workspace.project_id,
    resolvedRoot: workspace.resolved_root,
    guards: await Promise.all(
      input.orderedDocumentIds.map((id) =>
        chapterGuard(projectPath, workspace, tabs, input.storyId, id),
      ),
    ),
    request: {
      project_path: projectPath,
      story_id: input.storyId,
      ordered_document_ids: input.orderedDocumentIds,
    },
  });

  return {
    documents: response.documents,
    workspace: response.workspace,
    versions: response.versions,
  };
}

/** Open tabs must use their saved baseline, including when inactive or dirty. A closed
 * chapter contributes both the tree row the author saw and an exact disk snapshot.
 */
async function chapterGuard(
  projectPath: string,
  workspace: ProjectWorkspace,
  tabs: OpenDocumentTab[],
  storyId: string,
  documentId: string,
) {
  const tab = tabs.find(
    (t) => t.kind === 'manuscript' && t.storyId === storyId && t.documentId === documentId,
  );
  const reviewed = workspace.documents.find(
    (row) => row.story_id === storyId && row.id === documentId,
  );
  if (!reviewed) throw new Error('Refresh the chapter list before editing.');
  let version = tab?.diskVersion;
  if (!tab) {
    version = await invokeCommand<string>('chapter_review_version', {
      path: projectPath,
      projectId: workspace.project_id,
      resolvedRoot: workspace.resolved_root,
      storyId,
      documentId,
    });
  }
  if (!version) throw new Error('Reopen the chapter to check its saved version before editing.');
  return {
    story_id: storyId,
    document_id: documentId,
    disk_version: version,
    reviewed: tab ? null : reviewed,
  };
}
