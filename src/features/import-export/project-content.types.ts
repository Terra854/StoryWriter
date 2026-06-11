/**
 * Defines TypeScript contracts for Project content. These shapes mirror backend responses,
 * project files, or shared UI state used by the import export code.
 */
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/**
 * Describes the Import Export Notice shape used by the Project content workflow.
 */
export interface ImportExportNotice {
  path: string | null;
  item_id: string | null;
  reason: string;
}

/**
 * Describes the Exported Project File shape used by the Project content workflow.
 */
export interface ExportedProjectFile {
  item_id: string;
  kind: 'manuscript' | 'world_entry' | string;
  title: string;
  path: string;
}

/**
 * Describes the Imported Project Item shape used by the Project content workflow.
 */
export interface ImportedProjectItem {
  item_id: string;
  kind: 'manuscript' | 'world_entry' | string;
  title: string;
  source_path: string;
}

/**
 * Describes the Export Project Content Input shape used by the Project content workflow.
 */
export interface ExportProjectContentInput {
  projectPath: string;
  targetPath: string;
  includeManuscripts: boolean;
  includeWorldEntries: boolean;
  storyIds?: string[];
  documentIds?: string[];
  worldEntryIds?: string[];
}

/**
 * Describes the Export Project Content Result shape used by the Project content workflow.
 */
export interface ExportProjectContentResult {
  package: {
    id: string;
    target_path: string;
    included_ids: string[];
    status: string;
  };
  exported_files: ExportedProjectFile[];
  skipped: ImportExportNotice[];
  workspace: ProjectWorkspace;
}

/**
 * Describes the Import Clean Project Content Input shape used by the Project content workflow.
 */
export interface ImportCleanProjectContentInput {
  projectPath: string;
  sourcePaths: string[];
  importAs: 'manuscript' | 'world_entry';
  targetStoryId?: string | null;
  worldCategoryId?: string | null;
}

/**
 * Describes the Import Clean Project Content Result shape used by the Project content
 * workflow.
 */
export interface ImportCleanProjectContentResult {
  batch: {
    id: string;
    source_paths: string[];
    status: string;
  };
  imported_items: ImportedProjectItem[];
  skipped: ImportExportNotice[];
  workspace: ProjectWorkspace;
}
