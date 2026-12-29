/** Check ordered intake decisions, explicit duplicate handling and review-before-write. */
import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import {
  ProjectContentImportDialog,
  type PublishingDialogProps,
} from '../import-export/project-content';
import { runPublishing } from '../import-export/publishing-job';
import { open } from '@tauri-apps/plugin-dialog';

vi.mock('../import-export/publishing-job', () => ({ runPublishing: vi.fn() }));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));
const run = vi.mocked(runPublishing);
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
    resolved_root: '/resolved/book',
    active_story_id: 's',
    active_document_id: null,
    stories: [
      {
        id: 's',
        name: 'My story',
        project_id: 'p',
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
        id: 'c',
        project_id: 'p',
        name: 'Place',
        plural_name: 'Places',
        icon_key: '',
        accent_color: '',
        display_order: 1,
        default_open: true,
      },
    ],
  },
};
const review = {
  token: 'proof',
  target: 'My story',
  other_mode: 1,
  skipped: [{ path: '/in/invalid.md', item_id: null, reason: 'Invalid encoding' }],
  items: ['First', 'Next', 'Again', 'Done'].map((title, i) => ({
    id: 'part' + i,
    title,
    body: title + ' paragraph',
    source_path: '/in/book.md',
    summary: '',
    duplicate: i === 2,
    committed: i === 3,
    changed: i === 2,
    warnings: i === 0 ? ['Missing attachment'] : [],
  })),
};

beforeEach(() => {
  vi.clearAllMocks();
  run.mockReset();
});

/** Select a folder as the source and return after the dry run. */
async function discover() {
  vi.mocked(open).mockResolvedValueOnce('/in');
  fireEvent.click(screen.getByRole('button', { name: 'Choose folder' }));
  await screen.findByDisplayValue('/in');
  fireEvent.click(screen.getByRole('button', { name: 'Review import' }));
  await screen.findByText('Missing attachment');
}

it('reviews a folder and sends only the explicit ordered choices including merges and renamed parts', async () => {
  run.mockResolvedValueOnce(review).mockResolvedValueOnce({
    batch: { status: 'partial' },
    imported_items: [{ title: 'Renamed' }],
    skipped: review.skipped,
    workspace: props.workspace,
  });
  render(<ProjectContentImportDialog {...props} />);
  fireEvent.change(screen.getByLabelText('Split chapters'), { target: { value: 'heading' } });
  fireEvent.change(screen.getByLabelText('Heading level'), { target: { value: '2' } });
  await discover();
  const source = {
    project_path: '/book',
    project_id: 'p',
    resolved_root: '/resolved/book',
    source_paths: ['/in'],
    import_as: 'manuscript',
    target_story_id: 's',
    world_category_id: null,
    split: 'heading',
    level: 2,
    delimiter: '',
  };
  expect(run).toHaveBeenCalledTimes(1);
  expect(run.mock.calls[0].slice(0, 2)).toEqual(['review_content_import', source]);
  expect(screen.getByText('Invalid encoding')).toBeInTheDocument();
  expect(screen.getByText(/1 world entry in this package/)).toBeInTheDocument();
  expect(screen.getByText(/Changed since import/)).toBeInTheDocument();
  expect(screen.getByLabelText('Include Again')).not.toBeChecked();
  expect(screen.getByLabelText('Include Done')).not.toBeChecked();
  fireEvent.click(screen.getByRole('button', { name: 'Move Next up' }));
  fireEvent.change(screen.getByLabelText('Title 1'), { target: { value: 'Renamed' } });
  fireEvent.click(screen.getByLabelText('Merge First with previous'));
  expect(screen.getByRole('status')).toHaveTextContent('2 selected · 1 new item · 1 skipped');
  fireEvent.click(screen.getByRole('button', { name: 'Import files' }));
  expect(await screen.findByRole('status')).toHaveTextContent(/partial/i);
  expect(run.mock.calls[1].slice(0, 2)).toEqual([
    'apply_content_import',
    {
      source,
      token: 'proof',
      choices: [
        { id: 'part1', title: 'Renamed', merge_previous: false, allow_duplicate: false },
        { id: 'part0', title: 'First', merge_previous: true, allow_duplicate: false },
      ],
    },
  ]);
  expect(props.onWorkspaceChange).toHaveBeenCalledWith(props.workspace);
  expect(screen.getByRole('button', { name: 'Review import' })).toBeEnabled();
});

it('resumes a world import with the new category after the first committed batch', async () => {
  run
    .mockResolvedValueOnce(review)
    .mockResolvedValueOnce({
      batch: { status: 'cancelled' },
      imported_items: [{ title: 'First', source_path: '/in/book.md' }],
      skipped: [],
      workspace: props.workspace,
    })
    .mockResolvedValueOnce(review);
  const view = render(
    <ProjectContentImportDialog
      {...props}
      workspace={{ ...props.workspace, world_categories: [] }}
    />,
  );
  fireEvent.change(screen.getByLabelText('Import as'), { target: { value: 'world_entry' } });
  await discover();
  expect(run.mock.calls[0][1]).toMatchObject({ world_category_id: null });
  fireEvent.click(screen.getByRole('button', { name: 'Import files' }));
  await screen.findByText(/Cancelled · Imported 1 item\./);
  view.rerender(<ProjectContentImportDialog {...props} />);
  fireEvent.click(screen.getByRole('button', { name: 'Review import' }));
  await screen.findByText('Missing attachment');
  expect(run.mock.calls[2][1]).toMatchObject({ world_category_id: 'c' });
});

it('requires intentional copies and directs selected notes to the chosen category', async () => {
  run.mockResolvedValueOnce({ ...review, target: 'Places' }).mockResolvedValueOnce({
    batch: { status: 'cancelled' },
    imported_items: [],
    skipped: [],
    workspace: props.workspace,
  });
  render(<ProjectContentImportDialog {...props} />);
  fireEvent.change(screen.getByLabelText('Import as'), { target: { value: 'world_entry' } });
  await discover();
  expect(run.mock.calls[0][1]).toMatchObject({
    import_as: 'world_entry',
    target_story_id: null,
    world_category_id: 'c',
    split: 'file',
  });
  fireEvent.click(screen.getByLabelText('Include Again'));
  fireEvent.click(screen.getByRole('button', { name: 'Import files' }));
  expect(await screen.findByRole('status')).toHaveTextContent(/cancelled/i);
  expect(run.mock.calls[1][1]).toMatchObject({
    choices: [{ id: 'part0' }, { id: 'part1' }, { id: 'part2', allow_duplicate: true }],
  });
});

it('rejects missing delimiters and never commits before review or after going back', async () => {
  run.mockResolvedValueOnce(review);
  render(<ProjectContentImportDialog {...props} />);
  fireEvent.change(screen.getByLabelText('Source files'), { target: { value: '/a.docx\n/b.txt' } });
  fireEvent.change(screen.getByLabelText('Split chapters'), { target: { value: 'custom' } });
  expect(screen.getByRole('button', { name: 'Review import' })).toBeDisabled();
  fireEvent.change(screen.getByLabelText('Delimiter'), { target: { value: '~*~' } });
  fireEvent.click(screen.getByRole('button', { name: 'Review import' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Back' }));
  expect(screen.queryByRole('button', { name: 'Import files' })).not.toBeInTheDocument();
  expect(run).toHaveBeenCalledTimes(1);
  expect(run.mock.calls[0][1]).toMatchObject({
    source_paths: ['/a.docx', '/b.txt'],
    split: 'custom',
    delimiter: '~*~',
  });
});

it('withholds an old review after reopening the same project ID at another canonical root', async () => {
  run.mockResolvedValueOnce(review);
  const view = render(<ProjectContentImportDialog {...props} />);
  await discover();
  expect(screen.getByRole('button', { name: 'Import files' })).toBeEnabled();
  view.rerender(
    <ProjectContentImportDialog
      {...props}
      workspace={{ ...props.workspace, resolved_root: '/resolved/another-book' }}
    />,
  );
  expect(screen.getByRole('button', { name: 'Import files' })).toBeDisabled();
  expect(run).toHaveBeenCalledTimes(1);
});
