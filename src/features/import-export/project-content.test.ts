/**
 * Tests Project content behavior for the import export feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app import and export frontend behavior for Project Content.
 */
import { expect, it } from 'vitest';

import {
  exportProjectContentStatus,
  importCleanProjectContentStatus,
} from './project-content.store';

/**
 * Stores the workspace value used by the Project content workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Project',
  root_path: '/tmp/project',
  active_story_id: null,
  active_document_id: null,
  stories: [],
  documents: [],
};

/**
 * Covers the behavior where the app summarizes project export results with skipped files.
 */
it('summarizes project export results with skipped files', () => {
  expect(
    exportProjectContentStatus({
      package: {
        id: 'export-1',
        target_path: '/tmp/export',
        included_ids: ['chapter-1'],
        status: 'complete',
      },
      exported_files: [
        {
          item_id: 'chapter-1',
          kind: 'manuscript',
          title: 'Chapter',
          path: 'manuscripts/Chapter.md',
        },
      ],
      skipped: [{ path: null, item_id: 'missing', reason: 'Missing' }],
      workspace,
    }),
  ).toBe('Exported 1 file(s) to /tmp/export · 1 skipped.');
});

/**
 * Covers the behavior where the app summarizes clean project import results.
 */
it('summarizes clean project import results', () => {
  expect(
    importCleanProjectContentStatus({
      batch: {
        id: 'import-1',
        source_paths: ['/tmp/chapter.md'],
        status: 'complete',
      },
      imported_items: [
        {
          item_id: 'chapter-2',
          kind: 'manuscript',
          title: 'Chapter 2',
          source_path: '/tmp/chapter.md',
        },
        {
          item_id: 'entry-1',
          kind: 'world_entry',
          title: 'Archive',
          source_path: '/tmp/archive.md',
        },
      ],
      skipped: [],
      workspace,
    }),
  ).toBe('Imported 2 item(s).');
});
