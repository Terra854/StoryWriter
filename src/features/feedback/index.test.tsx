/** Reader intake is deliberately separate from manuscript conversion and edit proposals. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { createOpenDocumentTab } from '../editor/multiple-document-tabs.store';
import { newReviewItem, type ReviewLibrary } from '../review/library';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { FeedbackPanel } from './index';
import type { FeedbackPreview } from './types';

const mocks = vi.hoisted(() => ({ open: vi.fn(), invoke: vi.fn(), save: vi.fn() }));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: mocks.open }));
vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: mocks.invoke }));

const workspace: ProjectWorkspace = {
  project_id: 'owner',
  project_name: 'Book',
  root_path: 'chosen',
  resolved_root: 'physical',
  active_story_id: 's',
  active_document_id: 'd',
  stories: [],
  documents: [],
};
const tab = createOpenDocumentTab({
  storyId: 's',
  documentId: 'd',
  title: 'Chapter',
  content: 'Exact words. aaa.',
  diskVersion: 'disk',
});
const library: ReviewLibrary = {
  data: { version: 'library', items: [], passes: [], planned_revisions: [], planned_warning: null },
  busy: false,
  error: null,
  refresh: vi.fn(),
  save: mocks.save,
};
const rows: FeedbackPreview['rows'] = [
  {
    id: 'one',
    note: 'Review this',
    quote: 'Exact words',
    location: 'exact',
    start: 0,
    reviewer: 'Lin',
    date: null,
    duplicate: false,
  },
  {
    id: 'two',
    note: 'Repeated',
    quote: 'aa',
    location: 'ambiguous',
    start: null,
    reviewer: 'Pat',
    date: '2026-01-01',
    duplicate: false,
  },
  {
    id: 'two',
    note: 'Repeated',
    quote: 'aa',
    location: 'ambiguous',
    start: null,
    reviewer: 'Pat',
    date: null,
    duplicate: true,
  },
];
const preview: FeedbackPreview = {
  source: 'DOCX · reader.docx',
  token: 'preview',
  rows,
  warnings: ['Only visible text.'],
};

/** An activity swap keeps unfinished choices only for the same saved source. */
it('retains feedback drafts on remount without reusing a stale import selection', async () => {
  const { DraftSession, DraftSessionContext } = await import('../workspace/private-drafts');
  const session = new DraftSession();
  const show = (target: typeof tab) => <DraftSessionContext value={session}>
    <FeedbackPanel workspace={workspace} library={library} tab={target} />
  </DraftSessionContext>;
  const ui = render(show(tab));
  fireEvent.change(screen.getByLabelText('Reviewer if missing'), { target: { value: 'Private reviewer' } });
  fireEvent.click(screen.getByText('Choose feedback file'));
  fireEvent.click(await screen.findByLabelText('Add note 1 from Lin'));
  ui.rerender(<div />);
  ui.rerender(show({ ...tab, storyId: 'other' }));
  expect(screen.queryByDisplayValue('Private reviewer')).toBeNull();
  ui.rerender(show(tab));
  expect(screen.getByLabelText('Add note 1 from Lin')).toBeChecked();
  ui.rerender(show({ ...tab, diskVersion: 'new' }));
  expect(screen.getByLabelText('Reviewer if missing')).toHaveValue('Private reviewer');
  expect(screen.queryByText('Add selected notes')).toBeNull();
  expect(mocks.save).not.toHaveBeenCalled();
});

beforeEach(() => {
  mocks.open.mockReset().mockResolvedValue('folder/reader.docx');
  mocks.invoke.mockReset().mockResolvedValue(preview);
  mocks.save.mockReset().mockResolvedValue(true);
});

/** Unmatched input must be clearly labeled and the author alone chooses what to keep. */
it('sends checked identities for review without sending editable note text or modifying a chapter', async () => {
  render(<FeedbackPanel workspace={workspace} library={library} tab={tab} />);
  expect(mocks.invoke).not.toHaveBeenCalled();
  fireEvent.change(screen.getByLabelText('Reviewer if missing'), { target: { value: 'A reader' } });
  fireEvent.click(screen.getByText('Choose feedback file'));
  const note = await screen.findByLabelText('Add note 2 from Pat');
  expect(screen.getByText('Repeated quote · chapter note only')).toBeInTheDocument();
  expect(screen.getByLabelText('Add note 3 from Pat')).toBeDisabled();
  expect(note).not.toBeChecked();
  expect(screen.getByText('Add selected notes')).toBeDisabled();
  expect(mocks.save).not.toHaveBeenCalled();
  const source = {
    path: 'folder/reader.docx',
    reviewer: 'A reader',
    story_id: 's',
    document_id: 'd',
    disk_version: 'disk',
  };
  expect(mocks.invoke).toHaveBeenCalledWith('preview_editorial_feedback', {
    request: { project_path: 'chosen', project_id: 'owner', resolved_root: 'physical', source },
  });
  fireEvent.click(note);
  fireEvent.click(screen.getByText('Add selected notes'));
  await screen.findByText(/Added 1 note to the notebook/);
  expect(mocks.save).toHaveBeenCalledWith({
    action: 'import_feedback',
    import: { source, token: 'preview', ids: ['two'] },
  });
  expect(screen.queryByText('Repeated')).not.toBeInTheDocument();
});

/** A later library version cannot inherit a previous selection, even after a review refresh. */
it('blocks prior imports and discards checked rows after changing the version or reviewer', async () => {
  const item = { ...newReviewItem('s', 'feedback'), origin: 'feedback', origin_key: 'one' };
  const initial = { ...library, data: { ...library.data!, items: [item] } };
  const ui = render(<FeedbackPanel workspace={workspace} library={initial} tab={tab} />);
  fireEvent.click(screen.getByText('Choose feedback file'));
  expect(await screen.findByLabelText('Add note 1 from Lin')).toBeDisabled();
  fireEvent.click(screen.getByLabelText('Add note 2 from Pat'));
  ui.rerender(
    <FeedbackPanel
      workspace={workspace}
      library={{ ...initial, data: { ...initial.data, version: 'new' } }}
      tab={tab}
    />,
  );
  expect(screen.getByText('Add selected notes')).toBeDisabled();
  fireEvent.click(screen.getByText('Refresh preview'));
  await waitFor(() => expect(screen.getByLabelText('Add note 2 from Pat')).not.toBeChecked());
  fireEvent.change(screen.getByLabelText('Reviewer if missing'), { target: { value: 'Changed' } });
  expect(screen.queryByText('Add selected notes')).not.toBeInTheDocument();
  expect(mocks.save).not.toHaveBeenCalled();
});

/** Reopening or editing the chapter invalidates in-flight previews and their identities. */
it('drops local previews on dirty edits and on chapter switches', async () => {
  const ui = render(<FeedbackPanel workspace={workspace} library={library} tab={tab} />);
  fireEvent.click(screen.getByText('Choose feedback file'));
  fireEvent.click(await screen.findByLabelText('Add note 1 from Lin'));
  ui.rerender(
    <FeedbackPanel workspace={workspace} library={library} tab={{ ...tab, dirty: true }} />,
  );
  expect(screen.getByText(/Save this chapter/)).toBeInTheDocument();
  ui.rerender(
    <FeedbackPanel workspace={workspace} library={library} tab={{ ...tab, storyId: 'other' }} />,
  );
  expect(screen.queryByText('Add selected notes')).not.toBeInTheDocument();
  expect(mocks.save).not.toHaveBeenCalled();
});

/** Cancellation is inert. Unsupported files cannot create a notebook item. */
it('keeps cancelled or unsupported file selections read-only', async () => {
  mocks.open.mockResolvedValueOnce(null);
  mocks.invoke.mockRejectedValueOnce('No Word comments found.');
  render(<FeedbackPanel workspace={workspace} library={library} tab={tab} />);
  fireEvent.click(screen.getByText('Choose feedback file'));
  await waitFor(() => expect(screen.getByText('Choose feedback file')).toBeEnabled());
  expect(mocks.invoke).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Choose feedback file'));
  expect(await screen.findByRole('alert')).toHaveTextContent('No Word comments found.');
  expect(mocks.save).not.toHaveBeenCalled();
});
