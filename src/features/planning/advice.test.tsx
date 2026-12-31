/** Verify the reader's approval and stale-source boundaries without a provider. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { Advice } from './advice';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const ipc = vi.mocked(invokeCommand);
const workspace = {
  project_id: 'owner',
  root_path: '/book',
  resolved_root: '/book',
  stories: [{ name: 'PRIVATE' }],
} as ProjectWorkspace;
const text = 'An explicit promise';

/** The mock returns only the precise prompt and single-use operation ID it received. */
beforeEach(() => {
  ipc.mockReset();
  ipc.mockImplementation(async (name, args) => {
    if (name === 'preview_reader_advice') {
      const { request } = args as { request: { operation_id: string; text: string } };
      return {
        execution: { operation_id: request.operation_id },
        destination: 'local',
        body: {
          model: 'offline',
          messages: [
            { role: 'system', content: 'Discuss' },
            { role: 'user', content: request.text },
          ],
          max_tokens: 256,
          temperature: 0.1,
        },
      };
    }
    if (name === 'send_reader_advice') return 'A possible interpretation';
  });
});

/** Check preview alone never constitutes permission, even if the editor contains more text. */
it('shares only released words after explicit approval and never offers to edit', async () => {
  const recheck = vi.fn(async () => true);
  render(<Advice workspace={workspace} version="v" release={{ text, recheck }} close={vi.fn()} />);
  const send = await screen.findByRole('button', { name: 'Approve and send' });
  expect(ipc.mock.calls.map((c) => c[0])).toEqual(['preview_reader_advice']);
  fireEvent.click(send);
  fireEvent.click(send);
  await screen.findByText('A possible interpretation');
  expect(ipc.mock.calls.filter((c) => c[0] === 'send_reader_advice')).toHaveLength(1);
  expect(JSON.stringify(ipc.mock.calls)).not.toContain('PRIVATE');
  expect(recheck).toHaveBeenCalledTimes(3);
  expect(screen.queryByRole('button', { name: /apply/i })).toBeNull();
});

it('refuses changed evidence before send and revokes the approval when closed', async () => {
  const recheck = vi.fn(async () => false).mockResolvedValueOnce(true);
  const view = render(
    <Advice workspace={workspace} version="v" release={{ text, recheck }} close={vi.fn()} />,
  );
  fireEvent.click(await screen.findByRole('button', { name: 'Approve and send' }));
  await screen.findByRole('alert');
  view.unmount();
  expect(ipc.mock.calls.map((c) => c[0])).toEqual(['preview_reader_advice', 'cancel_ai_operation']);
});

it('withholds an answer if the released scene changed while awaiting the model', async () => {
  const recheck = vi
    .fn(async () => false)
    .mockResolvedValueOnce(true)
    .mockResolvedValueOnce(true);
  render(<Advice workspace={workspace} version="v" release={{ text, recheck }} close={vi.fn()} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Approve and send' }));
  await waitFor(() => expect(screen.getByRole('alert')).toBeInTheDocument());
  expect(screen.queryByText('A possible interpretation')).toBeNull();
});

it('keeps raw provider diagnostics out of reader view', async () => {
  const recheck = vi.fn(async () => true);
  render(<Advice workspace={workspace} version="v" release={{ text, recheck }} close={vi.fn()} />);
  const send = await screen.findByRole('button', { name: 'Approve and send' });
  ipc.mockRejectedValueOnce(new Error('PRIVATE path and provider response'));
  fireEvent.click(send);
  expect(await screen.findByRole('alert')).toHaveTextContent(/active model/);
  expect(screen.queryByText(/PRIVATE/)).toBeNull();
});
