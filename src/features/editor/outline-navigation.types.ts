/**
 * Defines TypeScript contracts for Outline navigation. These shapes mirror backend responses,
 * project files, or shared UI state used by the editor code.
 */
export type OutlineNavigationItemKind = 'heading' | 'scene';

/**
 * Describes the Outline Navigation Item shape used by the Outline navigation workflow.
 */
export interface OutlineNavigationItem {
  id: string;
  kind: OutlineNavigationItemKind;
  level: number;
  title: string;
  marker: string;
  line: number;
  position: number;
}

/**
 * Describes the Outline Navigation Model shape used by the Outline navigation workflow.
 */
export interface OutlineNavigationModel {
  documentKey: string | null;
  documentTitle: string;
  enabled: boolean;
  items: OutlineNavigationItem[];
  /** Share raw passage ranges with cursor navigation without parsing a second time. */
  scenes?: { start: number; end: number }[];
}

/**
 * Describes the Outline Navigation Build Input shape used by the Outline navigation workflow.
 */
export interface OutlineNavigationBuildInput {
  documentKey?: string | null;
  documentTitle?: string | null;
  content: string;
  enabled?: boolean;
}
