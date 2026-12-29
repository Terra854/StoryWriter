/** Guard user intent at the boundary between local guide management and a model request. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { createOpenDocumentTab } from '../../editor/multiple-document-tabs.store';
import type { ProjectWorkspace } from '../../workspace/projectWorkspace.types';
import { WritingGuidePicker } from './index';
import type { Guide, Library } from './library';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('../../../shared/api/tauriClient', () => ({ invokeCommand: invoke }));

const workspace: ProjectWorkspace = {
  project_id: 'book',
  project_name: 'Book',
  root_path: 'chosen',
  resolved_root: 'physical',
  active_story_id: 'story',
  active_document_id: 'first',
  stories: [
    {
      id: 'story',
      project_id: 'book',
      name: 'Part one',
      kind: 'story',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
      display_order: 0,
    },
  ],
  documents: [
    {
      story_id: 'story',
      id: 'first',
      title: 'Chapter one',
      kind: 'chapter',
      status: 'draft',
      content_path: 'first.md',
      metadata_path: 'first.json',
      display_order: 0,
      word_count: 10,
      scene_count: 1,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
};
const style: Guide = {
  id: 'style',
  kind: 'style',
  name: 'Spelling',
  instructions: 'Local private conventions',
  reference: null,
  subject: '',
  updated_at: '2026-03-01T10:00:00Z',
};
const example: Guide = {
  ...style,
  id: 'passage',
  kind: 'passage',
  name: 'Sample',
  instructions: '',
  reference: { story_id: 'story', document_id: 'first', start: 0, end: 5, disk_version: 'disk' },
};
const library: Library = {
  version: 'one',
  guides: [style, example],
  examples: { passage: 'Hello' },
};

beforeEach(() => {
  invoke.mockReset().mockResolvedValue(library);
});

/** Expansion loads the local file. Checking a single row sends only its ID and version. */
it('never attaches directions on load or substitutes an edited source', async () => {
  const onChange = vi.fn();
  const props = { workspace, selection: null, onChange };
  const ui = render(<WritingGuidePicker {...props} />);
  expect(invoke).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Writing guides'));
  const check = await screen.findByRole('checkbox', { name: 'Sample' });
  expect(invoke).toHaveBeenCalledWith('read_writing_guides', {
    request: { project_id: 'book', project_path: 'chosen', resolved_root: 'physical' },
  });
  expect(onChange).not.toHaveBeenCalled();
  fireEvent.click(check);
  const selection = { version: 'one', ids: ['passage'] };
  expect(onChange).toHaveBeenCalledWith(selection);
  const tab = createOpenDocumentTab({
    storyId: 'story',
    documentId: 'first',
    title: 'Chapter one',
    content: 'Changed',
    diskVersion: 'disk',
  });
  ui.rerender(
    <WritingGuidePicker
      {...props}
      selection={selection}
      tabs={[{ ...tab, dirty: true, storyId: 'other' }]}
    />,
  );
  expect(onChange).toHaveBeenCalledTimes(1);
  ui.rerender(
    <WritingGuidePicker {...props} selection={selection} tabs={[{ ...tab, dirty: true }]} />,
  );
  expect(onChange).toHaveBeenLastCalledWith(null);
  expect(check).toBeDisabled();
  expect(screen.queryByText('Hello')).not.toBeInTheDocument();
  ui.rerender(
    <WritingGuidePicker {...props} workspace={{ ...workspace, project_id: 'another' }} />,
  );
  expect(screen.queryByText('Local private conventions')).not.toBeInTheDocument();
});

/** Existing references never borrow a missing quote. Removal always has a second action. */
it('blocks stale examples and guards explicit deletion against the displayed version', async () => {
  invoke.mockResolvedValueOnce({ ...library, examples: {} });
  const onChange = vi.fn();
  render(<WritingGuidePicker workspace={workspace} selection={null} onChange={onChange} />);
  fireEvent.click(screen.getByText('Writing guides'));
  expect(await screen.findByRole('checkbox', { name: 'Sample' })).toBeDisabled();
  fireEvent.click(screen.getByRole('button', { name: 'Remove Sample' }));
  expect(invoke).toHaveBeenCalledTimes(1);
  invoke.mockResolvedValueOnce({ ...library, version: 'two', guides: [style] });
  fireEvent.click(screen.getByText('Confirm removal'));
  await waitFor(() =>
    expect(screen.queryByRole('checkbox', { name: 'Sample' })).not.toBeInTheDocument(),
  );
  expect(invoke).toHaveBeenLastCalledWith('save_writing_guides', {
    request: {
      owner: { project_id: 'book', project_path: 'chosen', resolved_root: 'physical' },
      version: 'one',
      change: { action: 'delete', id: 'passage' },
    },
  });
  expect(onChange).not.toHaveBeenCalled();
});

/** Saving a voice does not opt the resulting directions into the next request. */
it('keeps a conflicting voice edit available without losing the author’s work', async () => {
  const onChange = vi.fn();
  render(<WritingGuidePicker workspace={workspace} selection={null} onChange={onChange} />);
  fireEvent.click(screen.getByText('Writing guides'));
  fireEvent.click(await screen.findByRole('button', { name: 'Edit Spelling' }));
  fireEvent.change(screen.getByLabelText('Guide type'), { target: { value: 'voice' } });
  expect(screen.getByText('Save guide')).toBeDisabled();
  fireEvent.change(screen.getByLabelText('Character'), { target: { value: 'Ada' } });
  fireEvent.change(screen.getByLabelText('Directions'), { target: { value: 'Clipped speech.' } });
  invoke.mockRejectedValueOnce('The library changed.');
  fireEvent.click(screen.getByText('Save guide'));
  expect(await screen.findByRole('alert')).toHaveTextContent('The library changed.');
  expect(screen.getByLabelText('Directions')).toHaveValue('Clipped speech.');
  expect(invoke.mock.lastCall?.[1].request.change.guide).toMatchObject({
    id: 'style',
    kind: 'voice',
    subject: 'Ada',
    instructions: 'Clipped speech.',
  });
  expect(onChange).not.toHaveBeenCalled();
});

/** A selected range is bound to saved files. Native code re-reads and verifies the quote. */
it('saves only source coordinates, including emoji and browser-normalized newlines', async () => {
  const onChange = vi.fn();
  render(<WritingGuidePicker workspace={workspace} selection={null} onChange={onChange} />);
  fireEvent.click(screen.getByText('Writing guides'));
  fireEvent.click(await screen.findByRole('button', { name: 'New guide' }));
  fireEvent.change(screen.getByLabelText('Guide type'), { target: { value: 'passage' } });
  fireEvent.change(screen.getByLabelText('Guide name'), { target: { value: 'Rhythm' } });
  invoke.mockResolvedValueOnce({ content: 'A\r\n😀Hello\r\nB', disk_version: 'version' });
  fireEvent.change(screen.getByLabelText('Saved chapter'), {
    target: { value: JSON.stringify(['story', 'first']) },
  });
  const area = (await screen.findByLabelText(
    'Select an example in the saved text',
  )) as typeof window.HTMLTextAreaElement.prototype;
  area.focus();
  area.setSelectionRange(2, 9);
  fireEvent.select(area);
  expect(screen.getByText('😀Hello')).toBeInTheDocument();
  fireEvent.click(screen.getByText('Save guide'));
  await screen.findByRole('button', { name: 'New guide' });
  const request = invoke.mock.lastCall?.[1].request;
  expect(request.change.guide.reference).toEqual({
    story_id: 'story',
    document_id: 'first',
    start: 2,
    end: 9,
    disk_version: 'version',
  });
  expect(JSON.stringify(request)).not.toContain('Hello');
  expect(onChange).not.toHaveBeenCalled();
});
