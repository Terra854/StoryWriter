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

import type {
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
  active_document: ProjectDocumentContent | null;
}

/**
 * Describes the Reorder Chapters Response shape used by the Rename and reorder chapters
 * workflow.
 */
interface ReorderChaptersResponse {
  documents: WorkspaceDocument[];
  workspace: ProjectWorkspace;
}

/** Calls the backend command that performs the rename chapter workflow. */
export async function renameChapter(
  projectPath: string,
  input: RenameChapterInput,
): Promise<RenameChapterResult> {
  const response = await invokeCommand<RenameChapterResponse>('rename_chapter', {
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
    activeDocument: response.active_document,
  };
}

/** Calls the backend command that performs the reorder chapters workflow. */
export async function reorderChapters(
  projectPath: string,
  input: ReorderChaptersInput,
): Promise<ReorderChaptersResult> {
  const response = await invokeCommand<ReorderChaptersResponse>('reorder_chapters', {
    request: {
      project_path: projectPath,
      story_id: input.storyId,
      ordered_document_ids: input.orderedDocumentIds,
    },
  });

  return {
    documents: response.documents,
    workspace: response.workspace,
  };
}
