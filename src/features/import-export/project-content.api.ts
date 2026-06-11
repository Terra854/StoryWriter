/**
 * Wraps Tauri command calls for Project content. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  ExportProjectContentInput,
  ExportProjectContentResult,
  ImportCleanProjectContentInput,
  ImportCleanProjectContentResult,
} from './project-content.types';

/**
 * Performs the export Project Content operation used by the Project content workflow.
 */
export function exportProjectContent(
  input: ExportProjectContentInput,
): Promise<ExportProjectContentResult> {
  return invokeCommand<ExportProjectContentResult>('export_project_content', {
    request: {
      project_path: input.projectPath,
      target_path: input.targetPath,
      include_manuscripts: input.includeManuscripts,
      include_world_entries: input.includeWorldEntries,
      story_ids: input.storyIds ?? [],
      document_ids: input.documentIds ?? [],
      world_entry_ids: input.worldEntryIds ?? [],
    },
  });
}

/**
 * Performs the import Clean Project Content operation used by the Project content workflow.
 */
export function importCleanProjectContent(
  input: ImportCleanProjectContentInput,
): Promise<ImportCleanProjectContentResult> {
  return invokeCommand<ImportCleanProjectContentResult>('import_clean_project_content', {
    request: {
      project_path: input.projectPath,
      source_paths: input.sourcePaths,
      import_as: input.importAs,
      target_story_id: input.targetStoryId ?? null,
      world_category_id: input.worldCategoryId ?? null,
    },
  });
}
