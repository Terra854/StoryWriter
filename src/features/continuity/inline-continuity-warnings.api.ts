/**
 * Wraps Tauri command calls for Inline continuity warnings. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invoke } from '@tauri-apps/api/core';

import type {
  InlineContinuityWarningsRequest,
  InlineContinuityWarningsResult,
} from './inline-continuity-warnings.types';

/**
 * Describes the Backend Inline Continuity Warnings Response shape used by the Inline
 * continuity warnings workflow.
 */
interface BackendInlineContinuityWarningsResponse {
  warnings: Array<{
    id: string;
    issue_id: string;
    document_id: string;
    range: { start: number; end: number };
    severity: 'High' | 'Warning' | 'Info' | string;
    message: string;
    related_entry_ids: string[];
    related_fact_ids: string[];
    suggested_action?: string | null;
  }>;
  skipped_issue_ids: string[];
}

/** Calls the backend command that performs the get continuity warnings workflow. */
export async function getContinuityWarnings(
  request: InlineContinuityWarningsRequest,
): Promise<InlineContinuityWarningsResult> {
  const response = await invoke<BackendInlineContinuityWarningsResponse>(
    'get_continuity_warnings',
    {
      request: {
        document_id: request.documentId,
        document_length: request.documentLength,
        issues: request.issues,
      },
    },
  );

  return {
    warnings: response.warnings.map((warning) => ({
      id: warning.id,
      issueId: warning.issue_id,
      documentId: warning.document_id,
      range: warning.range,
      severity:
        warning.severity === 'High' || warning.severity === 'Info' ? warning.severity : 'Warning',
      message: warning.message,
      relatedEntryIds: warning.related_entry_ids ?? [],
      relatedFactIds: warning.related_fact_ids ?? [],
      suggestedAction: warning.suggested_action ?? null,
    })),
    skippedIssueIds: response.skipped_issue_ids,
  };
}
