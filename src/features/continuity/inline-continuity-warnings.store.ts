/**
 * Owns client-side state transitions for Inline continuity warnings. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import {
  canonicalContinuitySeverity,
  continuityAuditIssueSeverityClass,
} from './continuity-audit.store';
import type { ContinuityIssue } from './continuity-audit.types';
import type {
  InlineContinuityWarning,
  InlineContinuityWarningInput,
  InlineContinuityWarningsRequest,
  InlineContinuityWarningsResult,
} from './inline-continuity-warnings.types';

/**
 * Performs the build Inline Continuity Warnings operation used by the Inline continuity
 * warnings workflow.
 */
export function buildInlineContinuityWarnings(
  input: InlineContinuityWarningInput,
): InlineContinuityWarningsResult {
  if (!input.documentId) {
    return { warnings: [], skippedIssueIds: input.issues.map((issue) => issue.id) };
  }

  return projectInlineContinuityWarnings(
    {
      documentId: input.documentId,
      documentLength: input.content.length,
      issues: input.issues,
    },
    input.evidence,
  );
}

/**
 * Performs the project Inline Continuity Warnings operation used by the Inline continuity
 * warnings workflow.
 */
export function projectInlineContinuityWarnings(
  request: InlineContinuityWarningsRequest,
  evidence?: InlineContinuityWarningInput['evidence'],
): InlineContinuityWarningsResult {
  const warnings: InlineContinuityWarning[] = [];
  const skippedIssueIds: string[] = [];

  request.issues.forEach((issue) => {
    // The primary range is already included in the citations. Keep one issue identity
    // for review actions while allowing each passage to be navigated independently.
    const ranges = evidence?.[issue.id] ?? [issue.range];
    const before = warnings.length;
    ranges.forEach((range, index) => {
      const warning = inlineWarningFromIssue(
        { ...issue, range },
        request.documentId,
        request.documentLength,
      );
      if (!warning) return;
      if (index > 0) warning.id += `-${index}`;
      warnings.push(warning);
    });
    if (warnings.length === before) skippedIssueIds.push(issue.id);
  });

  warnings.sort(
    (left, right) =>
      left.range.start - right.range.start ||
      left.range.end - right.range.end ||
      left.issueId.localeCompare(right.issueId),
  );

  return { warnings, skippedIssueIds };
}

/**
 * Performs the inline Warning From Issue operation used by the Inline continuity warnings
 * workflow.
 */
export function inlineWarningFromIssue(
  issue: ContinuityIssue,
  documentId: string,
  documentLength: number,
): InlineContinuityWarning | null {
  const range = issue.range;
  if (
    !range ||
    issue.document_id !== documentId ||
    String(issue.status).toLocaleLowerCase() !== 'open' ||
    range.start < 0 ||
    range.start >= range.end ||
    range.end > documentLength
  ) {
    return null;
  }

  return {
    id: `inline-warning-${issue.id}`,
    issueId: issue.id,
    documentId: issue.document_id,
    range: { start: range.start, end: range.end },
    severity: canonicalContinuitySeverity(issue.severity),
    message: issue.message,
    relatedEntryIds: issue.related_entry_ids ?? [],
    relatedFactIds: issue.related_fact_ids ?? [],
    suggestedAction: issue.suggested_action ?? null,
  };
}

/**
 * Performs the inline Continuity Warning Class operation used by the Inline continuity
 * warnings workflow.
 */
export function inlineContinuityWarningClass(
  warning: Pick<InlineContinuityWarning, 'severity'>,
): string {
  return continuityAuditIssueSeverityClass(warning.severity);
}

/**
 * Performs the inline Continuity Warning By Issue Id operation used by the Inline continuity
 * warnings workflow.
 */
export function inlineContinuityWarningByIssueId(
  warnings: InlineContinuityWarning[],
  issueId: string | null | undefined,
): InlineContinuityWarning | null {
  if (!issueId) return null;
  return warnings.find((warning) => warning.issueId === issueId) ?? null;
}
