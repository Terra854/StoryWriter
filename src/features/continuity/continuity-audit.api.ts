/**
 * Wraps Tauri command calls for Continuity audit. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import type { EvidenceValidation } from '../search/story-memory.types';
import { invokeCommand } from '../../shared/api/tauriClient';
import { loadedDocumentToBackend, validateStoryEvidence } from '../search/project-search.api';
import type { SearchLoadedDocument } from '../search/project-search.types';
import { invokeReviewed } from '../ai/ai-operation';
import { hasContinuityProof } from './continuity-proof';
import type {
  ContinuityAuditInput,
  ContinuityAuditResponse,
  ContinuityIssue,
  ContinuityIssueStateResponse,
} from './continuity-audit.types';

/**
 * Performs the run Continuity Audit operation used by the Continuity audit workflow.
 */
export function runContinuityAudit(
  projectPath: string,
  input: ContinuityAuditInput,
): Promise<ContinuityAuditResponse> {
  return invokeReviewed<ContinuityAuditResponse>(
    input.aiOperation,
    'continuity',
    'run_continuity_audit',
    {
      request: {
        project_path: projectPath,
        story_id: input.storyId,
        document_id: input.documentId,
        model_response: input.modelResponse ?? null,
        model_responses: input.modelResponses ?? [],
        max_passes: input.maxPasses ?? null,
        loaded_document: {
          story_id: input.loadedDocument.storyId,
          document_id: input.loadedDocument.documentId,
          title: input.loadedDocument.title,
          content: input.loadedDocument.content,
          word_count: input.loadedDocument.wordCount,
          scene_count: input.loadedDocument.sceneCount,
        },
        loaded_context_documents: (input.loadedContextDocuments ?? []).map((document) => ({
          story_id: document.storyId,
          document_id: document.documentId,
          title: document.title,
          content: document.content,
          word_count: document.wordCount,
          scene_count: document.sceneCount,
        })),
        context_documents: (input.contextDocuments ?? []).map((document) => ({
          story_id: document.storyId,
          document_id: document.documentId,
          source: document.source ?? null,
          reason: document.reason ?? null,
          priority: document.priority ?? null,
        })),
      },
    },
  );
}

/**
 * Performs the update Continuity Issue State operation used by the Continuity audit workflow.
 */
export function updateContinuityIssueState(
  projectPath: string,
  documentId: string,
  issueId: string,
  status: 'open' | 'resolved' | 'ignored' | 'planned_revision',
  note?: string | null,
  issue?: ContinuityIssue,
  loadedDocuments: SearchLoadedDocument[] = [],
): Promise<ContinuityIssueStateResponse> {
  return invokeCommand<ContinuityIssueStateResponse>('update_continuity_issue_state', {
    request: {
      project_path: projectPath,
      document_id: documentId,
      issue_id: issueId,
      story_id: issue?.story_id ?? null,
      issue,
      loaded_documents: loadedDocuments.map(loadedDocumentToBackend),
      status,
      note: note ?? null,
    },
  });
}

/**
 * Performs the create Planned Revision From Continuity Issue operation used by the Continuity
 * audit workflow.
 */
export function createPlannedRevisionFromContinuityIssue(
  projectPath: string,
  documentId: string,
  issue: ContinuityIssue,
  note?: string | null,
  loadedDocuments: SearchLoadedDocument[] = [],
): Promise<ContinuityIssueStateResponse> {
  return invokeCommand<ContinuityIssueStateResponse>(
    'create_planned_revision_from_continuity_issue',
    {
      request: {
        project_path: projectPath,
        document_id: documentId,
        issue,
        story_id: issue.story_id ?? null,
        loaded_documents: loadedDocuments.map(loadedDocumentToBackend),
        note: note ?? null,
      },
    },
  );
}

/** Relocation can help navigation, but it cannot validate a correction against new prose. */
export async function validateContinuityIssue(
  projectPath: string,
  issue: ContinuityIssue,
  loadedDocuments: SearchLoadedDocument[] = [],
): Promise<boolean> {
  if (!hasContinuityProof(issue) || !issue.evidence?.length) return false;
  const check = await validateStoryEvidence(
    projectPath,
    issue.evidence,
    issue.dependencies ?? [],
    loadedDocuments,
  );
  return (
    check.dependencies_current &&
    check.results.length === issue.evidence.length &&
    check.results.every((item) => item.status === 'current' && item.anchor !== null)
  );
}

/** Validate overlapping findings against one current source snapshot without sharing approval. */
export async function validateContinuityIssues(
  projectPath: string,
  issues: ContinuityIssue[],
  loadedDocuments: SearchLoadedDocument[],
): Promise<boolean[]> {
  const results = await invokeCommand<EvidenceValidation[]>('validate_story_groups', {
    projectPath,
    loadedDocuments: loadedDocuments.map(loadedDocumentToBackend),
    groups: issues.map((issue) => ({
      anchors: issue.evidence ?? [],
      dependencies: issue.dependencies ?? [],
    })),
  });
  if (results.length !== issues.length) return issues.map(() => false);
  return issues.map((issue, index) => {
    const check = results[index];
    return (
      hasContinuityProof(issue) &&
      !!issue.evidence?.length &&
      check.dependencies_current &&
      check.results.length === issue.evidence.length &&
      check.results.every((r) => r.status === 'current' && r.anchor !== null)
    );
  });
}
