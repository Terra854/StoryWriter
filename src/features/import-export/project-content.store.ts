/**
 * Owns client-side state transitions for Project content. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type {
  ExportProjectContentResult,
  ImportCleanProjectContentResult,
} from './project-content.types';

/**
 * Performs the export Project Content Status operation used by the Project content workflow.
 */
export function exportProjectContentStatus(result: ExportProjectContentResult): string {
  const skipped = result.skipped.length;
  const suffix = skipped > 0 ? ` · ${skipped} skipped` : '';
  return `Exported ${result.exported_files.length} file(s) to ${result.package.target_path}${suffix}.`;
}

/**
 * Performs the import Clean Project Content Status operation used by the Project content
 * workflow.
 */
export function importCleanProjectContentStatus(result: ImportCleanProjectContentResult): string {
  const skipped = result.skipped.length;
  const suffix = skipped > 0 ? ` · ${skipped} skipped` : '';
  return `Imported ${result.imported_items.length} item(s)${suffix}.`;
}
