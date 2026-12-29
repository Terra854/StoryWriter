/**
 * Wraps Tauri command calls for Revision history. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  ListRevisionsResult,
  PreviewRevisionResult,
  RevisionAttributionResult,
  RevisionOwner,
  RestoreRevisionInput,
  RestoreRevisionResult,
  RevisionTarget,
} from './revision-history.types';

/**
 * Performs the list Revisions operation used by the Revision history workflow.
 */
export function listRevisions(
  projectPath: string,
  target: RevisionTarget,
): Promise<ListRevisionsResult> {
  return invokeCommand<ListRevisionsResult>('list_revisions', {
    request: {
      project_path: projectPath,
      target_type: target.targetType,
      story_id: target.storyId ?? null,
      document_id: target.documentId ?? null,
      entry_id: target.entryId ?? null,
    },
  });
}

/** Repair only the manifest whose damaged lines the author has inspected. */
export function repairRevisionHistory(
  projectPath: string,
  expectedManifestVersion: string,
  owner: RevisionOwner,
) {
  return invokeCommand<string>('repair_revision_history', {
    projectPath,
    expectedManifestVersion,
    owner,
  });
}

/**
 * Performs the preview Revision operation used by the Revision history workflow.
 */
export function previewRevision(
  projectPath: string,
  revisionId: string,
  owner: RevisionOwner,
): Promise<PreviewRevisionResult> {
  return invokeCommand<PreviewRevisionResult>('preview_revision', {
    owner,
    request: {
      project_path: projectPath,
      revision_id: revisionId,
    },
  });
}

/**
 * Performs the summarize Revision Attribution operation used by the Revision history workflow.
 */
export function summarizeRevisionAttribution(
  projectPath: string,
  target: RevisionTarget,
): Promise<RevisionAttributionResult> {
  return invokeCommand<RevisionAttributionResult>('summarize_revision_attribution', {
    request: {
      project_path: projectPath,
      target_type: target.targetType,
      story_id: target.storyId ?? null,
      document_id: target.documentId ?? null,
      entry_id: target.entryId ?? null,
    },
  });
}

/**
 * Performs the restore Revision operation used by the Revision history workflow.
 */
export function restoreRevision(
  projectPath: string,
  input: RestoreRevisionInput,
): Promise<RestoreRevisionResult> {
  return invokeCommand<RestoreRevisionResult>('restore_revision', {
    owner: input.owner,
    previewToken: input.previewToken,
    expectedDiskVersion: input.expectedDiskVersion ?? null,
    request: {
      project_path: projectPath,
      revision_id: input.revisionId,
      expected_current_content: input.expectedCurrentContent ?? null,
    },
  });
}
