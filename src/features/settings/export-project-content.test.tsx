/**
 * Tests Export project content behavior for the settings feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app settings frontend behavior for Export Project Content.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ProjectContentExportDialog } from '../import-export/project-content';

/**
 * Stores the export Project Content value used by the Export project content workflow.
 */
const exportProjectContent = vi.fn();

vi.mock('../../features/import-export/project-content.api', () => ({
  exportProjectContent: (...args: unknown[]) => exportProjectContent(...args),
  importCleanProjectContent: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn(),
}));

/**
 * Stores the workspace value used by the Export project content workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Project',
  root_path: '/tmp/project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Story',
      kind: 'novel',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
      display_order: 1,
    },
  ],
  documents: [
    {
      id: 'chapter-1',
      story_id: 'story-main',
      title: 'Chapter 1',
      kind: 'chapter',
      status: 'draft',
      content_path: '',
      metadata_path: '',
      display_order: 1,
      word_count: 10,
      scene_count: 1,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
  world_categories: [],
  world_entries: [],
};

/**
 * Covers the behavior where the app exports project content from the File menu dialog.
 */
it('exports project content from the File menu dialog', async () => {
  exportProjectContent.mockResolvedValue({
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
        title: 'Chapter 1',
        path: 'manuscripts/Story/Chapter-1.md',
      },
    ],
    skipped: [],
    workspace,
  });

  render(
    <ProjectContentExportDialog
      open
      onClose={() => undefined}
      projectPath="/tmp/project"
      workspace={workspace}
      onWorkspaceChange={vi.fn()}
    />,
  );

  fireEvent.change(screen.getByLabelText('Export folder'), {
    target: { value: '/tmp/export' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Export content' }));

  await waitFor(() =>
    expect(exportProjectContent).toHaveBeenCalledWith(
      expect.objectContaining({
        projectPath: '/tmp/project',
        targetPath: '/tmp/export',
        includeManuscripts: true,
        includeWorldEntries: true,
      }),
    ),
  );
  expect(await screen.findByText('Exported 1 file(s) to /tmp/export.')).toBeInTheDocument();
});
