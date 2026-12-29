/** Verify that editable disclosure requires a current selection and an explicit second action. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { createOpenDocumentTab } from '../editor/multiple-document-tabs.store';
import {
  ProjectContentExportDialog,
  type PublishingDialogProps,
} from '../import-export/project-content';
import { runPublishing } from '../import-export/publishing-job';

vi.mock('../import-export/publishing-job', () => ({ runPublishing: vi.fn() }));
const run = vi.mocked(runPublishing);
const chapter = createOpenDocumentTab({
  storyId: 's',
  documentId: 'one',
  title: 'Draft',
  content: 'Private revision',
});
const world = createOpenDocumentTab({
  kind: 'worldEntry',
  entryId: 'island',
  title: 'Island',
  content: 'Private note',
});
const props: PublishingDialogProps = {
  projectPath: '/book',
  onClose: vi.fn(),
  onSaveAll: vi.fn(),
  onWorkspaceChange: vi.fn(),
  tabs: [],
  workspace: {
    project_id: 'p',
    project_name: 'Book',
    root_path: '/book',
    active_story_id: 's',
    active_document_id: 'one',
    stories: ['s', 't'].map((id, i) => ({
      id,
      name: 'Story ' + id,
      project_id: 'p',
      kind: 'novel',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
      display_order: i,
    })),
    documents: ['s', 't'].map((story_id) => ({
      id: 'one',
      story_id,
      title: 'Chapter ' + story_id,
      kind: 'chapter',
      status: 'draft',
      content_path: '',
      metadata_path: '',
      display_order: 1,
      word_count: 1,
      scene_count: 1,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    })),
    world_entries: [
      {
        id: 'island',
        name: 'Island',
        project_id: 'p',
        category_id: 'c',
        aliases: [],
        summary: '',
        status: 'draft',
        notes_path: '',
        pinned: false,
      },
    ],
  },
};
const review = {
  token: 'approved',
  target_path: '/out/Proof',
  warnings: ['Linked image omitted'],
  files: [
    {
      path: 'Story/Chapter.md',
      title: 'Chapter s',
      kind: 'manuscript',
      item_id: 'one',
      story_id: 's',
      order: 1,
      summary: null,
    },
  ],
};

/** Choose an explicit new package under a parent directory. */
function destination() {
  fireEvent.change(screen.getByLabelText('Export folder'), { target: { value: '/out' } });
  fireEvent.change(screen.getByLabelText('New folder name'), { target: { value: 'Proof' } });
}

beforeEach(() => {
  vi.clearAllMocks();
  run.mockReset();
});

it('reviews the acknowledged disk version only after all draft saves finish', async () => {
  run.mockResolvedValueOnce(review);
  const onSaveAll = vi.fn(async () => {
    view.rerender(
      <ProjectContentExportDialog {...props} tabs={[{ ...chapter, diskVersion: 'new' }]} />,
    );
    return true;
  });
  const view = render(
    <ProjectContentExportDialog
      {...props}
      tabs={[{ ...chapter, dirty: true }]}
      onSaveAll={onSaveAll}
    />,
  );
  destination();
  fireEvent.click(screen.getByRole('button', { name: 'Save all and review' }));
  expect(await screen.findByRole('button', { name: 'Export content' })).toBeEnabled();
  expect(onSaveAll).toHaveBeenCalledOnce();
  expect(run).toHaveBeenCalledOnce();
  expect(run.mock.calls[0][0]).toBe('review_editable_export');
  expect(screen.getByRole('status')).toHaveTextContent('Review 1 file before exporting.');
});

it('keeps world content private by default and publishes the reviewed qualified chapter list', async () => {
  run.mockResolvedValueOnce(review).mockResolvedValueOnce({
    package: { target_path: '/out/Proof', status: 'complete' },
    exported_files: review.files,
    skipped: [],
    workspace: props.workspace,
  });
  render(<ProjectContentExportDialog {...props} tabs={[{ ...world, dirty: true }]} />);
  destination();
  expect(screen.getByRole('checkbox', { name: 'World entries' })).not.toBeChecked();
  fireEvent.click(screen.getByLabelText('Chapter t'));
  fireEvent.click(screen.getByRole('button', { name: 'Review export' }));
  expect(await screen.findByText('Linked image omitted')).toBeInTheDocument();
  expect(run).toHaveBeenCalledTimes(1);
  const selection = {
    project_path: '/book',
    project_id: 'p',
    parent: '/out',
    name: 'Proof',
    chapters: [{ story_id: 's', id: 'one' }],
    world_entry_ids: [],
    include_world_entries: false,
  };
  expect(run.mock.calls[0].slice(0, 2)).toEqual(['review_editable_export', selection]);
  fireEvent.click(screen.getByRole('button', { name: 'Export content' }));
  expect(await screen.findByText(/Exported 1 file/)).toBeInTheDocument();
  expect(run.mock.calls[1].slice(0, 2)).toEqual([
    'apply_editable_export',
    { selection, token: 'approved' },
  ]);
});

it('requires renewed consent after a selected draft changes and surfaces failed saves', async () => {
  const dirty = { ...chapter, dirty: true };
  const onSaveAll = vi.fn().mockResolvedValue(false);
  run.mockResolvedValueOnce(review);
  const view = render(
    <ProjectContentExportDialog {...props} tabs={[dirty]} onSaveAll={onSaveAll} />,
  );
  destination();
  expect(screen.getByRole('button', { name: 'Review export' })).toBeDisabled();
  fireEvent.click(screen.getByRole('button', { name: 'Save all and review' }));
  expect(await screen.findByRole('alert')).toHaveTextContent(/save/i);
  expect(run).not.toHaveBeenCalled();
  fireEvent.click(screen.getByLabelText(/Use saved versions/));
  fireEvent.click(screen.getByRole('button', { name: 'Review export' }));
  expect(await screen.findByRole('button', { name: 'Export content' })).toBeInTheDocument();
  view.rerender(
    <ProjectContentExportDialog
      {...props}
      tabs={[{ ...dirty, generation: 2 }]}
      onSaveAll={onSaveAll}
    />,
  );
  expect(screen.getByRole('button', { name: 'Review export' })).toBeDisabled();
  expect(screen.queryByRole('button', { name: 'Export content' })).not.toBeInTheDocument();
});

it('never broadens an empty selection and warns on dirty world entries after opt-in', () => {
  render(<ProjectContentExportDialog {...props} tabs={[{ ...world, dirty: true }]} />);
  destination();
  fireEvent.click(screen.getByLabelText('Manuscripts'));
  expect(screen.getByRole('button', { name: 'Review export' })).toBeDisabled();
  fireEvent.click(screen.getByLabelText('World entries'));
  expect(screen.getByLabelText(/Use saved versions/)).toBeInTheDocument();
  fireEvent.click(screen.getByLabelText(/Use saved versions/));
  expect(screen.getByRole('button', { name: 'Review export' })).toBeEnabled();
  fireEvent.click(screen.getByLabelText('Island'));
  expect(screen.getByRole('button', { name: 'Review export' })).toBeDisabled();
});

it('cancels work without dismissing the dialog and ignores late events after unmount', async () => {
  let finish!: (value: unknown) => void;
  run.mockImplementation(
    () =>
      new Promise((resolve) => {
        finish = resolve;
      }),
  );
  const view = render(<ProjectContentExportDialog {...props} />);
  destination();
  fireEvent.click(screen.getByRole('button', { name: 'Review export' }));
  const signal = run.mock.calls[0][2];
  expect(screen.getByRole('status')).toHaveTextContent(/review/i);
  fireEvent.click(screen.getByRole('button', { name: 'Cancel operation' }));
  expect(signal.aborted).toBe(true);
  expect(props.onClose).not.toHaveBeenCalled();
  view.unmount();
  await act(async () => {
    finish(review);
  });
  expect(props.onWorkspaceChange).not.toHaveBeenCalled();
});

it('handles Escape and restores the invoking control when the dialog closes', async () => {
  const button = document.createElement('button');
  document.body.append(button);
  button.focus();
  const view = render(<ProjectContentExportDialog {...props} />);
  const dialog = screen.getByRole('dialog', { name: 'Export Project Content' });
  expect(dialog).toHaveAttribute('open');
  fireEvent.keyDown(dialog, { key: 'Escape' });
  await waitFor(() => expect(props.onClose).toHaveBeenCalledOnce());
  view.unmount();
  expect(button).toHaveFocus();
  button.remove();
});

/** Never authorize removal from a folder name, or carry confirmation across destinations. */
it('requires a reviewed receipt and separate confirmation for interrupted exports', async () => {
  const rows = [
    { path: '/out/temporary', bytes: 34, files: 2, token: 'checked' },
    { path: '/out/unknown', bytes: 0, files: 0, token: null },
  ];
  run.mockResolvedValueOnce(rows).mockResolvedValueOnce(rows).mockResolvedValueOnce([]);
  render(<ProjectContentExportDialog {...props} />);
  destination();
  const inspect = async () => {
    fireEvent.click(screen.getByText('Review interrupted exports'));
    fireEvent.click(await screen.findByText('Review removal'));
  };
  await inspect();
  expect(screen.getByText(/Inspect manually/)).toBeVisible();
  expect(run).toHaveBeenCalledOnce();
  fireEvent.change(screen.getByLabelText('Export folder'), { target: { value: '/another' } });
  expect(screen.queryByText('Delete temporary files')).toBeNull();
  destination();
  await inspect();
  fireEvent.click(screen.getByText('Delete temporary files'));
  await screen.findByText(/No inactive registered copies/);
  expect(run.mock.calls[2].slice(0, 2)).toEqual([
    'interrupted_exports',
    { parent: '/out', remove: 'checked' },
  ]);
});
