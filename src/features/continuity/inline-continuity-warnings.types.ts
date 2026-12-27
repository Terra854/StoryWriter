/**
 * Defines TypeScript contracts for Inline continuity warnings. These shapes mirror backend
 * responses, project files, or shared UI state used by the continuity code.
 */
import type {
  AuditCitation,
  ContinuityIssue,
  ContinuityIssueRange,
} from './continuity-audit.types';

/**
 * Describes the Inline Continuity Warnings Request shape used by the Inline continuity
 * warnings workflow.
 */
export interface InlineContinuityWarningsRequest {
  documentId: string;
  documentLength: number;
  issues: ContinuityIssue[];
}

/**
 * Describes the Inline Continuity Warning shape used by the Inline continuity warnings
 * workflow.
 */
export interface InlineContinuityWarning {
  id: string;
  issueId: string;
  documentId: string;
  /** Raw passage identity when the editor normalized the file's line endings. */
  sourceStart?: number;
  range: ContinuityIssueRange;
  severity: 'High' | 'Warning' | 'Info';
  message: string;
  relatedEntryIds: string[];
  relatedFactIds: string[];
  suggestedAction?: string | null;
}

/**
 * Describes the Inline Continuity Warnings Result shape used by the Inline continuity warnings
 * workflow.
 */
export interface InlineContinuityWarningsResult {
  warnings: InlineContinuityWarning[];
  skippedIssueIds: string[];
}

/**
 * Describes the Inline Continuity Warning Input shape used by the Inline continuity warnings
 * workflow.
 */
export interface InlineContinuityWarningInput {
  documentId?: string | null;
  content: string;
  issues: ContinuityIssue[];
  evidence?: Record<string, AuditCitation[]>;
}
