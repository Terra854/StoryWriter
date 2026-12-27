/** Keyboard review exercises the same versioned desktop boundary as the world sidebar. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { WorldFactReview } from './world-fact-review';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

/** Keep parsed facts and the acknowledged version together in each response. */
const details = (version: string, status?: string) => ({
  disk_version: version,
  entry: { id: 'e', name: 'Nara' },
  notes: '',
  workspace: {},
  facts: status ? [{ id: 'f', predicate: 'Home', value: 'Quay', status, source: 'Ledger' }] : [],
});
beforeEach(() => {
  vi.mocked(invokeCommand).mockReset();
});

it('creates only a proposal from a named source, then requires an explicit guarded acceptance', async () => {
  vi.mocked(invokeCommand)
    .mockResolvedValueOnce(details('a'))
    .mockResolvedValueOnce(details('b', 'proposed'))
    .mockResolvedValueOnce(details('c', 'accepted'));
  const saved = vi.fn();
  render(
    <WorldFactReview
      projectPath="p"
      entryId="e"
      dirty={false}
      onSaved={saved}
      onOpenSource={vi.fn()}
    />,
  );
  const field = await screen.findByLabelText('Fact predicate');
  field.focus();
  expect(document.activeElement).toBe(field);
  fireEvent.change(field, { target: { value: 'Home' } });
  fireEvent.change(screen.getByLabelText('Fact value'), { target: { value: 'Quay' } });
  fireEvent.change(screen.getByLabelText('Named source'), { target: { value: 'Ledger' } });
  fireEvent.submit(field.closest('form')!);
  const accept = await screen.findByRole('button', { name: 'Accept Home' });
  expect(invokeCommand).toHaveBeenCalledWith('review_world_fact', {
    request: expect.objectContaining({
      action: 'propose',
      source: 'Ledger',
      expected_disk_version: 'a',
    }),
  });
  accept.focus();
  expect(document.activeElement).toBe(accept);
  fireEvent.click(accept);
  await waitFor(() => expect(saved).toHaveBeenCalledTimes(2));
  expect(invokeCommand).toHaveBeenLastCalledWith('review_world_fact', {
    request: expect.objectContaining({
      action: 'accept',
      fact_id: 'f',
      expected_disk_version: 'b',
    }),
  });
});

it('forwards committed versions to the original owner after the review panel closes', async () => {
  let finish!: (value: ReturnType<typeof details>) => void;
  const pending = new Promise<ReturnType<typeof details>>((resolve) => {
    finish = resolve;
  });
  vi.mocked(invokeCommand)
    .mockResolvedValueOnce(details('a', 'proposed'))
    .mockReturnValueOnce(pending);
  const saved = vi.fn();
  const ui = render(
    <WorldFactReview
      projectPath="p"
      entryId="e"
      dirty={false}
      onSaved={saved}
      onOpenSource={vi.fn()}
      loadedDocuments={[{ storyId: 's', documentId: 'chapter-1', title: 'Opening', content: '' }]}
    />,
  );
  fireEvent.click(await screen.findByRole('button', { name: 'Accept Home' }));
  ui.unmount();
  const acknowledged = details('b', 'accepted');
  finish(acknowledged);
  await waitFor(() => expect(saved).toHaveBeenCalledWith(acknowledged));
  expect(invokeCommand).toHaveBeenLastCalledWith(
    'review_world_fact',
    expect.objectContaining({
      loadedDocuments: [
        expect.objectContaining({ story_id: 's', document_id: 'chapter-1', content: '' }),
      ],
    }),
  );
});

it('blocks dirty decisions and leaves a conflicting rejection available for review', async () => {
  vi.mocked(invokeCommand)
    .mockResolvedValueOnce(details('a', 'proposed'))
    .mockRejectedValueOnce(new Error('save_conflict'));
  const props = { projectPath: 'p', entryId: 'e', onSaved: vi.fn(), onOpenSource: vi.fn() };
  const ui = render(<WorldFactReview {...props} dirty />);
  const reject = await screen.findByRole('button', { name: 'Reject Home' });
  expect(reject.hasAttribute('disabled')).toBe(true);
  ui.rerender(<WorldFactReview {...props} dirty={false} />);
  fireEvent.click(reject);
  expect((await screen.findByRole('alert')).textContent).toMatch(/save_conflict/);
  expect(props.onSaved).not.toHaveBeenCalled();
  expect(screen.getByRole('button', { name: 'Refresh facts' })).toBeTruthy();
});
