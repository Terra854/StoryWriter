/**
 * Defines TypeScript contracts for Entity peek cards. These shapes mirror backend responses,
 * project files, or shared UI state used by the context code.
 */
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/**
 * Describes the Entity Peek Fact shape used by the Entity peek cards workflow.
 */
export interface EntityPeekFact {
  id: string;
  predicate: string;
  value: string;
  source: string;
  status: string;
  active: boolean;
  valid_from?: number | null;
  valid_to?: number | null;
}

/**
 * Describes the Entity Peek Card Data shape used by the Entity peek cards workflow.
 */
export interface EntityPeekCardData {
  entry_id: string;
  name: string;
  category_id: string;
  category_name: string;
  category_icon: string;
  category_accent: string;
  status: string;
  summary: string;
  pinned: boolean;
  current_state: string;
  facts: EntityPeekFact[];
  notes_excerpt: string;
}

/**
 * Describes the Entity Peek Card Result shape used by the Entity peek cards workflow.
 */
export interface EntityPeekCardResult {
  card: EntityPeekCardData;
  workspace: ProjectWorkspace;
}

/**
 * Describes the Entity Peek Card Position shape used by the Entity peek cards workflow.
 */
export interface EntityPeekCardPosition {
  x: number;
  y: number;
}
