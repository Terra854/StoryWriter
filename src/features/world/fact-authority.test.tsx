/** Author decisions stay explicit even if quoted sources move or competing claims overlap. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { WorldFactReview } from './world-fact-review';
import { conflictingFacts } from './fact-authority';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const ipc = vi.mocked(invokeCommand);
const props = {
  entryId: 'e',
  projectPath: 'project',
  dirty: false,
  onSaved: vi.fn(),
  onOpenSource: vi.fn(),
};
const first = {
  id: 'a',
  status: 'accepted',
  predicate: 'Home',
  value: 'Cove',
  source: 'Notes',
  valid_from: 1,
  valid_to: 4,
  valid_to_order: 2,
};
const proposed = {
  id: 'b',
  status: 'proposed',
  predicate: 'home',
  value: 'Quay',
  source: 'Log',
  valid_from: 4,
  valid_from_order: 2,
};
const source = {
  project_id: 'project-id',
  kind: 'manuscript',
  story_id: 'story',
  document_id: 'chapter',
};
const provenance = {
  source,
  version: 'original',
  title: 'Page',
  field: 'body',
  quote: 'Cove',
  start: 0,
  end: 4,
  before: '',
  after: '',
  story_name: 'Story',
};
const cited = { ...first, provenance };
const record = {
  entry: { id: 'e', project_id: 'project-id' },
  workspace: {},
  disk_version: 'v',
  facts: [first, proposed],
};
const draft = { storyId: 'story', documentId: 'chapter', content: '', title: 'Page' };

beforeEach(() => {
  ipc.mockReset();
  vi.clearAllMocks();
});

it('compares inclusive boundaries, unknown order and exact values without counting inactive alternatives', () => {
  const inactive = ['proposed', 'rejected', 'deprecated'].map((status) => ({ ...first, status }));
  const same = { ...first, value: proposed.value };
  const facts = [...inactive, same, first, proposed];
  expect(conflictingFacts(proposed, facts)).toEqual([first]);
  expect(conflictingFacts({ ...proposed, valid_from_order: 3 }, facts)).toEqual([]);
  expect(conflictingFacts({ ...proposed, valid_from_order: null }, facts)).toEqual([first]);
  expect(conflictingFacts({ ...proposed, predicate: 'Home port' }, facts)).toEqual([]);
});

it('previews an overlapping claim, supports cancellation and requires separate confirmation', async () => {
  ipc.mockResolvedValueOnce(record).mockResolvedValueOnce({
    ...record,
    disk_version: 'v2',
    facts: [first, { ...proposed, status: 'accepted' }],
  });
  render(<WorldFactReview {...props} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Accept home' }));
  expect(screen.getByText(/could dispute/)).toBeInTheDocument();
  expect(screen.getByText(/Cove · Notes/)).toBeInTheDocument();
  fireEvent.click(screen.getByText('Cancel decision'));
  expect(ipc).toHaveBeenCalledTimes(1);
  fireEvent.click(screen.getByRole('button', { name: 'Accept home' }));
  fireEvent.click(screen.getByText('Accept conflicting fact'));
  await waitFor(() => expect(props.onSaved).toHaveBeenCalledTimes(1));
  expect(ipc).toHaveBeenLastCalledWith(
    'review_world_fact',
    expect.objectContaining({
      request: expect.objectContaining({
        action: 'accept',
        fact_id: 'b',
        expected_disk_version: 'v',
      }),
    }),
  );
});

it('offers a reversible withdrawal for a disputed fact and never applies it while dirty', async () => {
  const disputed = {
    ...record,
    facts: [first],
    assessments: [{ classification: 'disputed', reason: 'Check both.' }],
  };
  ipc.mockResolvedValueOnce(disputed).mockResolvedValueOnce({
    ...record,
    disk_version: 'v2',
    facts: [{ ...first, status: 'deprecated' }],
  });
  const ui = render(<WorldFactReview {...props} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Withdraw Home' }));
  expect(screen.getByText(/revision history/)).toBeInTheDocument();
  expect(ipc).toHaveBeenCalledTimes(1);
  ui.rerender(<WorldFactReview {...props} dirty />);
  expect(screen.getByRole('button', { name: 'Confirm withdrawal' })).toBeDisabled();
  ui.rerender(<WorldFactReview {...props} />);
  fireEvent.click(screen.getByRole('button', { name: 'Confirm withdrawal' }));
  expect(await screen.findByText(/Fact withdrawn/)).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Withdraw Home' })).not.toBeInTheDocument();
  expect(ipc).toHaveBeenLastCalledWith(
    'review_world_fact',
    expect.objectContaining({
      request: expect.objectContaining({
        action: 'withdraw',
        fact_id: 'a',
        expected_disk_version: 'v',
      }),
    }),
  );
});

it('checks approved citations together against saved sources and matching open drafts only', async () => {
  const anchors = ['current', 'relocated', 'missing', 'changed', 'ambiguous'];
  const facts = anchors.map((id) => ({ ...cited, id, provenance: { ...provenance, version: id } }));
  ipc
    .mockResolvedValueOnce({ ...record, facts })
    .mockResolvedValueOnce({ results: anchors.map((status) => ({ status, anchor: provenance })) })
    .mockResolvedValueOnce({ results: anchors.map(() => ({ status: 'changed', anchor: null })) });
  render(
    <WorldFactReview
      {...props}
      loadedDocuments={[draft, { ...draft, documentId: 'private', content: 'unrelated' }]}
    />,
  );
  expect(await screen.findByText('Saved citation · Current')).toBeInTheDocument();
  expect(screen.getByText('Saved citation · Moved or revised')).toBeInTheDocument();
  expect(screen.getByText('Saved citation · Source missing')).toBeInTheDocument();
  expect(screen.getByText('Saved citation · Quotation changed')).toBeInTheDocument();
  expect(screen.getByText('Saved citation · Ambiguous match')).toBeInTheDocument();
  expect(screen.getAllByText('Open draft · Quotation changed')).toHaveLength(5);
  expect(ipc).toHaveBeenCalledTimes(3);
  expect(ipc).toHaveBeenLastCalledWith('validate_story_evidence', {
    request: expect.objectContaining({
      loaded_documents: [expect.objectContaining({ document_id: 'chapter', content: '' })],
    }),
  });
  expect(props.onSaved).not.toHaveBeenCalled();
});

it('discards a late citation response after refresh and leaves authority unchanged when verification fails', async () => {
  let finish!: (value: unknown) => void;
  const current = { ...record, facts: [cited] };
  ipc
    .mockResolvedValueOnce(current)
    .mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          finish = resolve;
        }),
    )
    .mockResolvedValueOnce({ ...current, disk_version: 'v2' })
    .mockRejectedValueOnce(Error('offline'));
  render(<WorldFactReview {...props} />);
  await waitFor(() => expect(ipc).toHaveBeenCalledTimes(2));
  fireEvent.click(screen.getByText('Refresh facts'));
  expect(await screen.findByText('Saved citation · Check unavailable')).toBeInTheDocument();
  await act(async () => finish({ results: [{ status: 'current', anchor: provenance }] }));
  expect(screen.queryByText('Saved citation · Current')).not.toBeInTheDocument();
  expect(screen.getByText(/accepted ·/)).toBeInTheDocument();
  expect(props.onSaved).not.toHaveBeenCalled();
});
