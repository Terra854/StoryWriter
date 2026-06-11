/**
 * Defines shared TypeScript data contracts for Revision Continuity. These contracts keep
 * feature stores, APIs, and components aligned.
 */
export interface Revision {
  id: string;
  targetType: string;
  targetId: string;
  source: string;
  summary: string;
  createdAt: string;
}

/**
 * Describes the Continuity Issue shape used by the Revision Continuity workflow.
 */
export interface ContinuityIssue {
  id: string;
  documentId: string;
  severity: 'info' | 'warning' | 'error';
  message: string;
  relatedFactIds: string[];
  status: 'open' | 'resolved' | 'ignored';
}
