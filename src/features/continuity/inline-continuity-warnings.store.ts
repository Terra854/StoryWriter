/**
 * Owns client-side state transitions for Inline continuity warnings. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import {
  canonicalContinuitySeverity,
  continuityAuditIssueSeverityClass,
} from './continuity-audit.store';
import type { ContinuityIssue } from './continuity-audit.types';
import { hasContinuityProof, manuscriptLocations } from './continuity-proof';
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

  // Only draw verified local anchors against the exact visible raw text. Older
  // projections without an evidence envelope retain their historical range API.
  const evidence = { ...input.evidence };
  const issues = input.issues.map((issue) => {
    if (!issue.evidence) return issue;
    evidence[issue.id] = manuscriptLocations(issue)
      .filter((a) => input.content.slice(a.start, a.end) === a.quote)
      .map(({ start, end }) => ({ section_id: 'manuscript', start, end }));
    return hasContinuityProof(issue)
      ? issue
      : {
          ...issue,
          message: 'Review only · ' + issue.message,
          suggested_action: null,
        };
  });
  const result = projectInlineContinuityWarnings(
    {
      documentId: input.documentId,
      documentLength: input.content.length,
      issues,
    },
    evidence,
  );
  if (!result.warnings.length || !input.content.includes('\r\n')) return result;

  // Map the distinct raw UTF-16 boundaries in a single scan. Ranges may overlap.
  // Keep the original start for callbacks shared with the source-based review panel.
  const offsets = new Map<number, number>();
  const endpoints = result.warnings.flatMap(({ range }) => [range.start, range.end]);
  let removed = 0;
  let next = input.content.indexOf('\r\n');
  for (const position of endpoints.sort((a, b) => a - b)) {
    while (next >= 0 && next + 2 <= position) {
      removed++;
      next = input.content.indexOf('\r\n', next + 2);
    }
    offsets.set(position, position - removed);
  }
  for (const warning of result.warnings) {
    const { start, end } = warning.range;
    warning.sourceStart = start;
    warning.range = { start: offsets.get(start)!, end: offsets.get(end)! };
  }
  return result;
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
    // Choosing between two accounts belongs to the audit. The inline summary
    // cannot confirm that choice and must not repeat an unsupported correction.
    suggestedAction:
      issue.claim_kind === 'record_conflict' && hasContinuityProof(issue)
        ? (issue.suggested_action ?? null)
        : null,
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
