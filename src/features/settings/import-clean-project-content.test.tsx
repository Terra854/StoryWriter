/**
 * Tests Import clean project content behavior for the settings feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app settings frontend behavior for Import Clean Project Content.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ProjectContentImportDialog } from '../import-export/project-content';

/**
 * Stores the import Clean Project Content value used by the Import clean project content
 * workflow.
 */
const importCleanProjectContent = vi.fn();

vi.mock('../../features/import-export/project-content.api', () => ({
  exportProjectContent: vi.fn(),
  importCleanProjectContent: (...args: unknown[]) => importCleanProjectContent(...args),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn(),
}));

/**
 * Stores the workspace value used by the Import clean project content workflow.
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
  documents: [],
  world_categories: [
    {
      id: 'cat_character',
      project_id: 'project-1',
      name: 'Character',
      plural_name: 'Characters',
      icon_key: 'user',
      accent_color: '#d4a24c',
      display_order: 1,
      default_open: true,
    },
  ],
  world_entries: [],
};

/**
 * Covers the behavior where the app imports clean files into the selected project target.
 */
it('imports clean files into the selected project target', async () => {
  const onWorkspaceChange = vi.fn();
  importCleanProjectContent.mockResolvedValue({
    batch: { id: 'import-1', source_paths: ['/tmp/yuzuki.md'], status: 'complete' },
    imported_items: [
      {
        item_id: 'entry_yuzuki',
        kind: 'world_entry',
        title: 'Yuzuki',
        source_path: '/tmp/yuzuki.md',
      },
    ],
    skipped: [],
    workspace,
  });

  render(
    <ProjectContentImportDialog
      open
      onClose={() => undefined}
      projectPath="/tmp/project"
      workspace={workspace}
      onWorkspaceChange={onWorkspaceChange}
    />,
  );

  fireEvent.change(screen.getByLabelText('Source files'), {
    target: { value: '/tmp/yuzuki.md' },
  });
  fireEvent.change(screen.getByLabelText('Import as'), {
    target: { value: 'world_entry' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Import files' }));

  await waitFor(() =>
    expect(importCleanProjectContent).toHaveBeenCalledWith(
      expect.objectContaining({
        projectPath: '/tmp/project',
        sourcePaths: ['/tmp/yuzuki.md'],
        importAs: 'world_entry',
        worldCategoryId: 'cat_character',
      }),
    ),
  );
  expect(await screen.findByText('Imported 1 item(s).')).toBeInTheDocument();
  expect(onWorkspaceChange).toHaveBeenCalledWith(workspace);
});
