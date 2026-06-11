/**
 * Defines TypeScript contracts for Save and save all. These shapes mirror backend responses,
 * project files, or shared UI state used by the editor code.
 */
import type { OpenDocumentTab } from './multiple-document-tabs.types';

/**
 * Describes the Save All Result shape used by the Save and save all workflow.
 */
export interface SaveAllResult {
  savedTabs: OpenDocumentTab[];
  savedCount: number;
  failedCount: number;
}

/**
 * Names the Save Document Tab contract so related code can share one typed shape.
 */
export type SaveDocumentTab = (tab: OpenDocumentTab) => Promise<OpenDocumentTab>;
