/**
 * Wraps Tauri command calls for Edit manuscript text. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectDocumentContent } from '../workspace/projectWorkspace.types';

import type {
  EditManuscriptTextInput,
  EditManuscriptTextResult,
} from './edit-manuscript-text.types';

/**
 * Describes the Edit Manuscript Text Response shape used by the Edit manuscript text workflow.
 */
interface EditManuscriptTextResponse {
  active_document: ProjectDocumentContent;
}

/** Calls the backend command that performs the save manuscript text workflow. */
export async function saveManuscriptText(
  projectPath: string,
  input: EditManuscriptTextInput,
): Promise<EditManuscriptTextResult> {
  const response = await invokeCommand<EditManuscriptTextResponse>('edit_manuscript_text', {
    guard: {
      expected_disk_version: input.diskVersion,
      expected_project_id: input.projectId,
      expected_root: input.resolvedRoot,
    },
    request: {
      project_path: projectPath,
      story_id: input.storyId,
      document_id: input.documentId,
      title: input.title ?? null,
      content: input.content,
      revision_source: input.revisionSource ?? null,
      revision_summary: input.revisionSummary ?? null,
    },
  });

  return {
    activeDocument: response.active_document,
  };
}

/** Recovery is separate from the canonical save, revision log, model context and diagnostic traces. */
export interface EditorDraft {
  id: string;
  /** Optional merge ancestor. An older checkpoint without a verified version stays review-only. */
  savedContent?: string;
  savedTitle?: string;
  baselineVersion?: string | null;
  metadataVersion?: string | null;
  factsVersion?: string | null;
  recoveryWarning?: string;
  entityLinks?: ProjectDocumentContent['entity_links'];
  projectId?: string;
  session?: string | null;
  generation?: number;
  origin?: string | null;
  recordedAt?: string | null;
  token?: string | null;
  others?: EditorDraft[];
  title: string;
  content: string;
  diskVersion: string | null;
  revisionSource?: string | null;
  revisionSummary?: string | null;
}

/** Read or update only one project-scoped recovery record in private application storage. */
export function recoverEditorDraft(
  projectPath: string,
  action: 'read' | 'write' | 'clear',
  tab: EditorDraft,
) {
  const {
    id,
    title,
    content,
    diskVersion,
    revisionSource,
    revisionSummary,
    projectId,
    session,
    generation,
    token,
    savedContent,
    savedTitle,
    baselineVersion,
    metadataVersion,
    factsVersion,
  } = tab;
  return invokeCommand<EditorDraft | null>('recover_editor_draft', {
    projectPath,
    action,
    draft: {
      id,
      title,
      content,
      diskVersion,
      revisionSource,
      revisionSummary,
      projectId,
      session,
      generation,
      token,
      savedContent,
      savedTitle,
      baselineVersion,
      metadataVersion,
      factsVersion,
    },
  });
}
