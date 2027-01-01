/** Author-controlled private records and exact UTF-16 anchors on synthetic projects. */
import {
  act,
  cleanup,
  fireEvent,
  render,
  renderHook,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { EvidenceAnchor } from '../search/story-memory.types';
import {
  newReviewItem,
  useReviewLibrary,
  type ReviewChange,
  type ReviewData,
  type ReviewItem,
  type ReviewLibrary,
  type ReviewPass,
} from './library';
import { Workbench, type WorkbenchProps } from './workbench';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const api = vi.mocked(invokeCommand);
const workspace = {
  project_id: 'p',
  root_path: 'open',
  resolved_root: 'resolved',
  stories: [
    { project_id: 'p', id: 's', name: 'Novel' },
    { project_id: 'p', id: 'second', name: 'Another story' },
  ],
  documents: [
    { story_id: 's', id: 'one', title: 'Opening' },
    { story_id: 's', id: 'two', title: 'Harbor' },
    { story_id: 'second', id: 'one', title: 'Different opening' },
  ],
} as ProjectWorkspace;
const body = '🌊\r\nGate\r\nGate';
const selection = {
  story_id: 's',
  document_id: 'one',
  disk_version: 'disk',
  start: 10,
  end: 14,
  quote: 'Gate',
  content: body,
};
const anchor: EvidenceAnchor = {
  source: { project_id: 'p', kind: 'manuscript', story_id: 's', document_id: 'one' },
  start: 10,
  end: 14,
  quote: 'Gate',
  before: '🌊\r\nGate\r\n',
  after: '',
  version: 'v1',
  field: 'body',
  title: 'Opening',
  story_name: 'Novel',
};
const note: ReviewItem = {
  ...newReviewItem('s', 'annotation'),
  id: 'note',
  title: 'Check the name',
  document_id: 'one',
  anchor,
  source_quote: 'Gate',
  body: 'Private observation',
};
const pass: ReviewPass = {
  id: 'pass',
  name: 'Structure',
  description: 'Opening sequence',
  status: 'active',
  kind: 'developmental',
  due_date: null,
  story_id: 's',
  created_at: 'start',
  updated_at: 'latest',
};
const task: ReviewItem = {
  ...newReviewItem('s', 'task'),
  id: 'task',
  title: 'Shorten opening',
  priority: 'high',
  category: 'Pacing',
  pass_id: 'pass',
  due_date: '2001-01-01',
};
const data: ReviewData = {
  version: 'v1',
  items: [],
  passes: [],
  planned_revisions: [],
  planned_warning: null,
};

/** Local form tests inspect the sole permitted mutation, without pretending to save a chapter. */
function setup(
  items: ReviewItem[] = [],
  passes: ReviewPass[] = [],
  overrides: Partial<WorkbenchProps> = {},
) {
  const save = vi.fn<ReviewLibrary['save']>().mockResolvedValue(true);
  const library: ReviewLibrary = {
    busy: false,
    error: null,
    refresh: vi.fn(),
    save,
    data: { ...data, items, passes },
  };
  const props: WorkbenchProps = {
    workspace,
    library,
    storyId: 's',
    documentId: 'one',
    selection,
    loadedDocuments: [{ storyId: 's', documentId: 'one', title: 'Opening', content: body }],
    onOpen: vi.fn(),
    ...overrides,
  };
  const ui = render(<Workbench {...props} />);
  return { props, ui, save };
}

/** Preserve the accessible field and button names used by keyboard-only authors. */
const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
const fill = (label: string, value: string) =>
  fireEvent.change(screen.getByLabelText(label), { target: { value } });
afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

/** Older notebooks may contain automatic High priorities. Keep the stored decision
 * intact and clarify that matching the source did not confirm the model's claim. */
it('explains legacy continuity labels without changing the saved priority', () => {
  const previous = { ...task, origin: 'continuity', provenance: 'Verified continuity finding · High' };
  const { save } = setup([previous]);
  click('Tasks');
  expect(screen.getByText(/Earlier model interpretation/)).toBeVisible();
  expect(screen.queryByText(/Verified continuity finding/)).toBeNull();
  expect(screen.getByText(/high priority/)).toBeVisible();
  expect(previous.provenance).toBe('Verified continuity finding · High');
  expect(save).not.toHaveBeenCalled();
});

/** Sidebar visibility, activity changes and story switches all unmount the notebook. */
it.each([
  ['Tasks', 'New task', 'Title', 'Save task'],
  ['Notes', 'New annotation', 'Title', 'Save annotation'],
  ['Passes', 'New pass', 'Pass name', 'Save pass'],
])('parks %s in the original story until confirmed save or cancellation', async (page, action, field, saveLabel) => {
  const { DraftSession, DraftSessionContext } = await import('../workspace/private-drafts');
  const session = new DraftSession();
  const { props, ui, save } = setup();
  const show = (storyId: string) =>
    <DraftSessionContext value={session}><Workbench {...props} storyId={storyId} /></DraftSessionContext>;
  ui.rerender(show('s'));
  click(page);
  click(action);
  fill(field, 'Private draft');
  ui.rerender(<div />);
  ui.rerender(show('second'));
  expect(screen.queryByDisplayValue('Private draft')).toBeNull();
  ui.rerender(show('s'));
  expect(screen.getByLabelText(field)).toHaveValue('Private draft');
  save.mockResolvedValueOnce(false);
  click(saveLabel);
  await waitFor(() => expect(save).toHaveBeenCalledOnce());
  ui.rerender(<div />);
  ui.rerender(show('s'));
  expect(screen.getByLabelText(field)).toHaveValue('Private draft');
  click(saveLabel);
  await screen.findByText('Saved to the private notebook.');
  expect(session.labels()).toEqual([]);
});

/** A late receipt retires the exact submitted draft, without publishing a stale snapshot
 * or clearing a newer edit made after reopening the panel. */
it.each([false, true])('reconciles a late notebook save after remount, newer edit %s', async (edited) => {
  const { DraftSession, DraftSessionContext } = await import('../workspace/private-drafts');
  const session = new DraftSession();
  let finish!: (response: ReviewData) => void;
  api.mockResolvedValueOnce(data)
    .mockImplementationOnce(() => new Promise((resolve) => { finish = resolve; }))
    .mockResolvedValueOnce(data);
  const { props, ui } = setup();
  function Panel() {
    const library = useReviewLibrary(workspace);
    return <Workbench {...props} library={library} />;
  }
  const panel = <DraftSessionContext value={session}><Panel /></DraftSessionContext>;
  ui.rerender(panel);
  fireEvent.click(await screen.findByText('Tasks'));
  click('New task');
  fill('Title', 'Submitted');
  click('Save task');
  expect(session.saving).toBe(true);
  ui.rerender(<div />);
  ui.rerender(panel);
  expect(await screen.findByLabelText('Title')).toHaveValue('Submitted');
  if (edited) fill('Title', 'Newer edit');
  await act(async () => finish({ ...data, version: 'v2' }));
  expect(session.saving).toBe(false);
  if (edited) expect(screen.getByLabelText('Title')).toHaveValue('Newer edit');
  else expect(screen.queryByLabelText('Title')).toBeNull();
  expect(session.labels()).toHaveLength(edited ? 1 : 0);
});

it('creates an annotation follow-up without substituting a different editor selection or resolving its source', async () => {
  const { save } = setup([note], [], { selection: { ...selection, start: 4, end: 8 } });
  click('Create task');
  expect(screen.getByText(/annotation’s original passage/)).toBeVisible();
  expect(screen.queryByRole('button', { name: 'Attach selection' })).toBeNull();
  click('Save task');
  await screen.findByText('Saved to the private notebook.');
  expect(save).toHaveBeenCalledExactlyOnceWith({
    action: 'save_item',
    item: expect.objectContaining({
      kind: 'task',
      origin: 'annotation',
      origin_key: note.id,
      status: 'open',
      document_id: 'one',
      anchor: null,
    }),
  });
});

it('does not replace unreadable native data with an editable empty notebook', async () => {
  api.mockResolvedValueOnce({ version: 'invalid', passes: [] });
  const { result } = renderHook(() => useReviewLibrary(workspace));
  await waitFor(() => expect(result.current.error).toContain('Could not read'));
  expect(result.current.data).toBeNull();
  expect(await result.current.save({ action: 'save_item', item: task })).toBe(false);
  expect(api).toHaveBeenCalledTimes(1);
});

it.each(['note', 'comment', 'highlight', 'bookmark'])(
  'binds a %s to the selected occurrence of repeated prose',
  async (kind) => {
    const { save } = setup();
    click('New annotation');
    fill('Annotation type', kind);
    fill('Title', 'Review second gate');
    fill('Details', 'Author only');
    expect(save).not.toHaveBeenCalled();
    click('Save annotation');
    await screen.findByText('Saved to the private notebook.');
    expect(save).toHaveBeenCalledExactlyOnceWith({
      action: 'save_item',
      target: selection,
      item: expect.objectContaining({
        annotation_type: kind,
        story_id: 's',
        document_id: 'one',
        title: 'Review second gate',
        body: 'Author only',
        anchor: null,
        source_quote: 'Gate',
        origin: 'author',
      }),
    });
    expect(api).not.toHaveBeenCalled();
  },
);

it('does not silently move or widen a pending attachment across a blank draft or a reused chapter slug', () => {
  const { props, ui, save } = setup();
  click('New annotation');
  fill('Title', 'Keep me');
  ui.rerender(
    <Workbench {...props} loadedDocuments={[{ ...props.loadedDocuments[0], content: '' }]} />,
  );
  expect(screen.getByRole('alert')).toHaveTextContent('selection');
  expect(screen.getByRole('button', { name: 'Save annotation' })).toBeDisabled();
  ui.rerender(<Workbench {...props} selection={{ ...selection, story_id: 'second' }} />);
  expect(screen.getByRole('button', { name: 'Save annotation' })).toBeDisabled();
  const moved = { ...selection, start: 4, end: 8 };
  ui.rerender(<Workbench {...props} selection={moved} />);
  expect(screen.getByLabelText('Title')).toHaveValue('Keep me');
  expect(screen.getByRole('button', { name: 'Save annotation' })).toBeDisabled();
  click('Attach selection');
  expect(screen.getByRole('button', { name: 'Save annotation' })).toBeEnabled();
  expect(save).not.toHaveBeenCalled();
});

it('retains an ambiguous quotation and requires explicit review for a new attachment', async () => {
  api.mockResolvedValue({
    results: [{ status: 'ambiguous', anchor: null }],
    dependencies_current: true,
  });
  const next = {
    ...selection,
    document_id: 'two',
    start: 0,
    end: 4,
    quote: 'Ship',
    content: 'Ship',
  };
  const { save } = setup([note], [], {
    documentId: 'two',
    selection: next,
    loadedDocuments: [{ storyId: 's', documentId: 'two', title: 'Harbor', content: 'Ship' }],
  });
  await screen.findByText('Multiple possible passages');
  expect(screen.getByRole('button', { name: 'Open passage' })).toBeDisabled();
  expect(screen.getByText('Gate')).toBeVisible();
  click('Edit');
  click('Reattach to selection');
  expect(screen.getByText('Ship')).toBeVisible();
  expect(screen.getByText('Gate')).toBeVisible();
  expect(save).not.toHaveBeenCalled();
  click('Save annotation');
  await screen.findByText('Saved to the private notebook.');
  expect(save).toHaveBeenCalledWith({
    action: 'save_item',
    target: next,
    item: { ...note, document_id: 'two' },
  });
});

it('navigates relocated text through the shell without mutating the persistent reference', async () => {
  api.mockResolvedValue({
    results: [{ status: 'relocated', anchor: { ...anchor, start: 4, end: 8 } }],
    dependencies_current: true,
  });
  const { props, save } = setup([note]);
  await screen.findByText(/matching passage found/);
  click('Open passage');
  expect(props.onOpen).toHaveBeenCalledWith(anchor);
  expect(save).not.toHaveBeenCalled();
  click('Delete');
  expect(save).not.toHaveBeenCalled();
  click('Confirm delete');
  await screen.findByText('Removed from the notebook.');
  expect(save).toHaveBeenCalledExactlyOnceWith({ action: 'delete_item', id: note.id });
});

it('keeps pass totals across filters, deferred work, closed items and other stories', () => {
  const deferred = {
    ...task,
    id: 'deferred',
    title: 'Review motive',
    priority: 'normal' as const,
    status: 'deferred' as const,
    due_date: null,
  };
  const closed = { ...task, id: 'finished', title: 'Read aloud', status: 'done' as const };
  const { ui, props } = setup(
    [task, deferred, closed, { ...task, story_id: 'second', id: 'foreign', title: 'Other story' }],
    [pass],
  );
  click('Passes');
  expect(screen.getByText('1 of 3 closed · 2 outstanding')).toBeVisible();
  expect(screen.getByText(/Reassign linked work/)).toBeVisible();
  click('View tasks');
  fireEvent.click(screen.getByText(/More filters/));
  fill('Filter by priority', 'high');
  fill('Filter by category', 'Pacing');
  fill('Filter by due date', 'overdue');
  expect(screen.getByText('1 of 3 tasks')).toBeVisible();
  expect(screen.getByText('1 of 3 closed · 2 outstanding')).toBeVisible();
  expect(screen.getByText(task.title)).toBeVisible();
  expect(screen.queryByText('Other story')).toBeNull();
  fill('Filter by status', 'done');
  expect(screen.getByText('No matching tasks.')).toBeVisible();
  expect(screen.getByText('1 of 3 closed · 2 outstanding')).toBeVisible();
  ui.rerender(
    <Workbench {...props} library={{ ...props.library, data: { ...data, passes: [pass] } }} />,
  );
  expect(screen.getByText('No linked work yet.')).toBeVisible();
  expect(screen.queryByRole('progressbar')).toBeNull();
});

it('creates a named pass, assigns a task and changes only the chosen task status', async () => {
  const { props, save, ui } = setup();
  click('Passes');
  click('New pass');
  fill('Pass name', 'Structure');
  fill('Pass type', 'line_edit');
  fill('Pass status', 'active');
  fill('Due date', '2030-10-10');
  click('Save pass');
  await screen.findByText('Saved to the private notebook.');
  expect(save).toHaveBeenCalledWith({
    action: 'save_pass',
    pass: expect.objectContaining({
      story_id: 's',
      kind: 'line_edit',
      name: 'Structure',
      due_date: '2030-10-10',
      status: 'active',
    }),
  });
  ui.rerender(
    <Workbench
      {...props}
      library={{ ...props.library, data: { ...data, passes: [pass], items: [task] } }}
    />,
  );
  click('View tasks');
  click('New task');
  expect(screen.getByLabelText('Revision pass')).toHaveValue('pass');
  fill('Title', 'Fix viewpoint');
  fill('Priority', 'high');
  fill('Category', 'Voice');
  click('Save task');
  await screen.findByText('Saved to the private notebook.');
  expect(save).toHaveBeenCalledWith({
    action: 'save_item',
    item: expect.objectContaining({
      priority: 'high',
      category: 'Voice',
      pass_id: 'pass',
      document_id: null,
      title: 'Fix viewpoint',
    }),
  });
  click('Defer');
  await screen.findByText('Shorten opening · Deferred');
  expect(save).toHaveBeenLastCalledWith({
    action: 'save_item',
    item: { ...task, status: 'deferred' },
  });
  click('Finish');
  await screen.findByText('Shorten opening · Done');
  ui.rerender(
    <Workbench
      {...props}
      library={{
        ...props.library,
        data: { ...data, items: [{ ...task, status: 'done' }], passes: [pass] },
      }}
    />,
  );
  click('Reopen');
  await screen.findByText('Shorten opening · Reopened');
  expect(save).toHaveBeenLastCalledWith({
    action: 'save_item',
    item: { ...task, status: 'reopened' },
  });
});

it('prevents an old form overwriting a refreshed task and supports explicit queue focus', () => {
  const { ui, props } = setup([task, { ...task, id: 'hidden', title: 'Unrelated' }], [pass], {
    focusItemId: task.id,
  });
  expect(screen.queryByText('Unrelated')).toBeNull();
  click('Edit');
  fill('Details', 'Unsaved author edits');
  ui.rerender(
    <Workbench
      {...props}
      library={{
        ...props.library,
        data: {
          ...data,
          passes: [pass],
          items: [{ ...task, body: 'External save' }],
          version: 'v2',
        },
      }}
    />,
  );
  expect(screen.getByRole('button', { name: 'Save task' })).toBeDisabled();
  expect(screen.getByLabelText('Details')).toHaveValue('Unsaved author edits');
  click('Cancel');
  click('Show all tasks');
  expect(
    within(screen.getByRole('article', { name: task.title })).getByText('External save'),
  ).toBeVisible();
});

it('pins native reads and writes to a project generation and refuses a late write from another tab', async () => {
  let complete!: (data: ReviewData) => void;
  api
    .mockResolvedValueOnce(data)
    .mockReturnValueOnce(
      new Promise((resolve) => {
        complete = resolve;
      }),
    )
    .mockResolvedValueOnce({ ...data, version: 'other' });
  const { result, rerender } = renderHook(({ w }) => useReviewLibrary(w, true), {
    initialProps: { w: workspace },
  });
  await waitFor(() => expect(result.current.data?.version).toBe('v1'));
  const previous = result.current;
  const request: ReviewChange = { action: 'save_item', item: task };
  let saving!: Promise<boolean>;
  act(() => {
    saving = previous.save(request);
  });
  expect(await previous.save(request)).toBe(false);
  expect(api).toHaveBeenNthCalledWith(2, 'update_editorial', {
    request: {
      owner: { project_path: 'open', resolved_root: 'resolved', project_id: 'p' },
      version: 'v1',
      change: request,
    },
  });
  rerender({ w: { ...workspace, resolved_root: 'replacement' } });
  await waitFor(() => expect(result.current.data?.version).toBe('other'));
  complete({ ...data, version: 'late' });
  expect(await saving).toBe(false);
  expect(await previous.save(request)).toBe(false);
  expect(result.current.data?.version).toBe('other');
  expect(api).toHaveBeenCalledTimes(3);
});

it('retains the last verified snapshot on conflicts and never automatically replays a mutation', async () => {
  api
    .mockResolvedValueOnce(data)
    .mockRejectedValueOnce(new Error('save_conflict: records changed'))
    .mockResolvedValueOnce({ ...data, version: 'v2' });
  const { result } = renderHook(() => useReviewLibrary(workspace));
  await waitFor(() => expect(result.current.data).toEqual(data));
  await act(async () => {
    expect(await result.current.save({ action: 'delete_item', id: 'a' })).toBe(false);
  });
  expect(result.current.error).toContain('Refresh');
  expect(result.current.data).toBe(data);
  act(() => result.current.refresh());
  await waitFor(() => expect(result.current.data?.version).toBe('v2'));
  expect(api.mock.calls.filter(([name]) => name === 'update_editorial')).toHaveLength(1);
});
