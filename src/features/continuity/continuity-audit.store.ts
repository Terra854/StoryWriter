/**
 * Owns client-side state transitions for Continuity audit. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { AssistantActiveDocumentInput } from '../ai/assistant-chat.types';
import type {
  ContinuityAuditInput,
  ContinuityAuditResponse,
  ContinuityIssue,
} from './continuity-audit.types';

/**
 * Performs the continuity Audit Can Run operation used by the Continuity audit workflow.
 */
export function continuityAuditCanRun(
  activeDocument: AssistantActiveDocumentInput | null | undefined,
): boolean {
  return (
    !!activeDocument && activeDocument.story_id !== 'world-entry' && !!activeDocument.document_id
  );
}

/**
 * Performs the build Continuity Audit Input operation used by the Continuity audit workflow.
 */
export function buildContinuityAuditInput(
  activeDocument: AssistantActiveDocumentInput,
): ContinuityAuditInput {
  return {
    storyId: activeDocument.story_id,
    documentId: activeDocument.document_id,
    loadedDocument: {
      storyId: activeDocument.story_id,
      documentId: activeDocument.document_id,
      title: activeDocument.title,
      content: activeDocument.content,
      wordCount: activeDocument.word_count,
      sceneCount: activeDocument.scene_count,
    },
  };
}

/**
 * Performs the continuity Issues From Response operation used by the Continuity audit
 * workflow.
 */
export function continuityIssuesFromResponse(
  response: ContinuityAuditResponse | null | undefined,
): ContinuityIssue[] {
  return response?.issues ?? [];
}

/**
 * Performs the active Continuity Issues operation used by the Continuity audit workflow.
 */
export function activeContinuityIssues(issues: ContinuityIssue[]): ContinuityIssue[] {
  return issues.filter((issue) => continuityIssueIsActive(issue));
}

/**
 * Performs the continuity Issue Is Active operation used by the Continuity audit workflow.
 */
export function continuityIssueIsActive(issue: ContinuityIssue): boolean {
  return String(issue.status || 'open').toLocaleLowerCase() === 'open';
}

/**
 * Performs the continuity Audit Issue Counts operation used by the Continuity audit workflow.
 */
export function continuityAuditIssueCounts(issues: ContinuityIssue[]) {
  return activeContinuityIssues(issues).reduce(
    (counts, issue) => {
      const severity = canonicalContinuitySeverity(issue.severity);
      if (severity === 'High') counts.high += 1;
      else if (severity === 'Info') counts.info += 1;
      else counts.warning += 1;
      counts.total += 1;
      return counts;
    },
    { total: 0, high: 0, warning: 0, info: 0 },
  );
}

/**
 * Performs the continuity Audit Issue Severity Class operation used by the Continuity audit
 * workflow.
 */
export function continuityAuditIssueSeverityClass(severity: string): string {
  const normalized = canonicalContinuitySeverity(severity);
  if (normalized === 'High') return 'sev-high';
  if (normalized === 'Info') return 'sev-info';
  return 'sev-warning';
}

/**
 * Performs the continuity Audit Issue Severity Label operation used by the Continuity audit
 * workflow.
 */
export function continuityAuditIssueSeverityLabel(severity: string): string {
  return canonicalContinuitySeverity(severity);
}

/**
 * Performs the continuity Audit Edit Suggestions operation used by the Continuity audit
 * workflow.
 */
export function continuityAuditEditSuggestions(issues: ContinuityIssue[]): ContinuityIssue[] {
  return activeContinuityIssues(issues).filter(
    (issue) => !!issue.suggested_action?.trim() || !!issue.suggested_edit,
  );
}

/**
 * Performs the canonical Continuity Severity operation used by the Continuity audit workflow.
 */
export function canonicalContinuitySeverity(severity: string): 'High' | 'Warning' | 'Info' {
  const normalized = severity.trim();
  if (normalized === 'High' || normalized === 'Info') return normalized;
  return 'Warning';
}

/**
 * Performs the requested Continuity Document Count operation used by the Continuity audit
 * workflow.
 */
export function requestedContinuityDocumentCount(
  response: ContinuityAuditResponse | null | undefined,
): number {
  return (response?.retrieval_steps ?? []).reduce(
    (total, step) => total + step.requested_documents.length,
    0,
  );
}
