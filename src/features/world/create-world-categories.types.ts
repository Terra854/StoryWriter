/**
 * Defines TypeScript contracts for Create world categories. These shapes mirror backend
 * responses, project files, or shared UI state used by the world code.
 */
import type { ProjectWorkspace, WorkspaceWorldCategory } from '../workspace/projectWorkspace.types';

/**
 * Describes the World Category Draft shape used by the Create world categories workflow.
 */
export interface WorldCategoryDraft {
  id?: string | null;
  name: string;
  plural_name: string;
  icon_key: string;
  accent_color: string;
  default_open?: boolean;
}

/**
 * Describes the Create World Category Input shape used by the Create world categories
 * workflow.
 */
export interface CreateWorldCategoryInput {
  name: string;
  pluralName?: string | null;
  iconKey: string;
  accentColor: string;
}

/**
 * Describes the Save World Categories Result shape used by the Create world categories
 * workflow.
 */
export interface SaveWorldCategoriesResult {
  categories: WorkspaceWorldCategory[];
  workspace: ProjectWorkspace;
}

/**
 * Describes the Create World Category Result shape used by the Create world categories
 * workflow.
 */
export interface CreateWorldCategoryResult {
  category: WorkspaceWorldCategory;
  workspace: ProjectWorkspace;
}
