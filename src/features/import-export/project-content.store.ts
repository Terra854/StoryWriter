/** Format exchange counts and terminal outcomes without implying that skipped files succeeded. */
import type {
  ExportProjectContentResult,
  ImportCleanProjectContentResult,
} from './project-content.types';

/** Keep singular and plural nouns consistent throughout review and outcome messages. */
export function exchangeCount(count: number, noun: string, plural = noun + 's') {
  return `${count.toLocaleString()} ${count === 1 ? noun : plural}`;
}

/** Name the actual location created by exclusive publication. */
export function exportProjectContentStatus(result: ExportProjectContentResult): string {
  const skipped = result.skipped.length;
  const suffix = skipped > 0 ? ` · ${skipped} skipped` : '';
  return `Exported ${exchangeCount(result.exported_files.length, 'file')} to ${result.package.target_path}${suffix}.`;
}

/** An interrupted batch may have committed items, so name both the outcome and the count. */
export function importCleanProjectContentStatus(result: ImportCleanProjectContentResult): string {
  const skipped = result.skipped.length;
  const suffix = skipped > 0 ? ` · ${skipped} skipped` : '';
  const status = result.batch.status;
  const label = status === 'complete' ? '' : `${status[0].toUpperCase()}${status.slice(1)} · `;
  return `${label}Imported ${exchangeCount(result.imported_items.length, 'item')}${suffix}.`;
}
