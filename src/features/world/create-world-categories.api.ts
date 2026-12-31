/**
 * Wraps Tauri command calls for Create world categories. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { WorldLibraryGuard } from './library-guard';

import type {
  CreateWorldCategoryInput,
  CreateWorldCategoryResult,
  SaveWorldCategoriesResult,
  WorldCategoryDraft,
} from './create-world-categories.types';

/**
 * Performs the create World Category operation used by the Create world categories workflow.
 */
export function createWorldCategory(
  projectPath: string,
  input: CreateWorldCategoryInput,
  guard: WorldLibraryGuard,
): Promise<CreateWorldCategoryResult> {
  return invokeCommand<CreateWorldCategoryResult>('create_world_category', {
    guard,
    request: {
      project_path: projectPath,
      name: input.name,
      plural_name: input.pluralName ?? null,
      icon_key: input.iconKey,
      accent_color: input.accentColor,
    },
  });
}

/**
 * Performs the save World Categories operation used by the Create world categories workflow.
 */
export function saveWorldCategories(
  projectPath: string,
  categories: WorldCategoryDraft[],
  guard: WorldLibraryGuard,
): Promise<SaveWorldCategoriesResult> {
  return invokeCommand<SaveWorldCategoriesResult>('save_world_categories', {
    guard,
    request: {
      project_path: projectPath,
      categories,
    },
  });
}
