/** Daily copies require a chosen destination and must never leak state across workspaces. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { open } from '@tauri-apps/plugin-dialog';
import { invokeCommand } from '../../shared/api/tauriClient';
import { useDailyBackup } from './daily-backup';
import { ProjectBackupDialog } from './project-backup';

vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));
vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const notify = vi.fn();
const off = { schedule: null, error: null };
const enabled = {
  schedule: {
    parent: '/copies',
    last_success: 100,
    last_folder: 'Verified folder',
  },
  error: null,
};
/** Mount the real dialog with the same lifetime as the active workspace. */
function Workspace({ source = '/book' }: { source?: string }) {
  const daily = useDailyBackup(source, 'id', notify);
  return <ProjectBackupDialog key={source} daily={daily} projectPath={source} onClose={vi.fn()} />;
}

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetAllMocks();
  vi.useRealTimers();
});

/** Keep-all is read-only. Changing the minimum or cancelling must revoke an earlier review. */
it('shows measured storage and moves only an explicitly confirmed, fresh native plan', async () => {
  vi.stubGlobal('__TAURI_INTERNALS__', {});
  const active = {
    ...enabled,
    schedule: { ...enabled.schedule, schedule_id: 'grant', last_bytes: 2048 },
    available_bytes: 1024,
  };
  const review = {
    minimum: 1,
    token: 'reviewed',
    verified: 2,
    protected: 1,
    bytes: 3072,
    recoverable: 1024,
    candidates: [{ name: 'Earlier folder', bytes: 1024 }],
  };
  vi.mocked(invokeCommand)
    .mockResolvedValueOnce(active)
    .mockResolvedValueOnce({
      ...active,
      review: { ...review, minimum: null, candidates: [], recoverable: 0 },
    })
    .mockResolvedValueOnce({ ...active, review })
    .mockResolvedValueOnce({ ...active, review })
    .mockResolvedValueOnce({ ...active, retired_folder: '/copies/retired' });
  render(<Workspace />);
  fireEvent.click(await screen.findByText('Daily backups · On'));
  expect(screen.getByText(/less space available/)).toBeVisible();
  const minimum = screen.getByLabelText('Minimum daily copies to keep');
  const inspect = screen.getByText('Review backup storage');
  expect(minimum).toHaveValue(null);
  fireEvent.click(inspect);
  await screen.findByText(/will stay in place/);
  expect(screen.queryByText('Move reviewed copies aside')).toBeNull();
  fireEvent.change(minimum, { target: { value: '0' } });
  expect(inspect).toBeDisabled();
  fireEvent.change(minimum, { target: { value: '1' } });
  fireEvent.click(inspect);
  await screen.findByText(/Earlier folder/);
  expect(screen.getByText(/Moving them frees no space/)).toBeVisible();
  fireEvent.click(screen.getByText('Cancel review'));
  expect(screen.queryByText('Move reviewed copies aside')).toBeNull();
  expect(invokeCommand).toHaveBeenCalledTimes(3);
  fireEvent.click(inspect);
  fireEvent.click(await screen.findByText('Move reviewed copies aside'));
  await screen.findByText('/copies/retired');
  expect(invokeCommand).toHaveBeenLastCalledWith('project_backup_schedule', {
    request: {
      source: '/book',
      project_id: 'id',
      action: 'apply_cleanup',
      minimum: 1,
      token: 'reviewed',
    },
  });
  expect(screen.queryByText('Move reviewed copies aside')).toBeNull();
});

/** Enabling never depends on the manual folder name or on saving a dirty draft. */
it('enables a verified daily backup only after choosing the destination and allows disabling', async () => {
  vi.stubGlobal('__TAURI_INTERNALS__', {});
  vi.mocked(invokeCommand)
    .mockResolvedValueOnce(off)
    .mockResolvedValueOnce(enabled)
    .mockResolvedValueOnce(off);
  render(<Workspace />);
  fireEvent.click(await screen.findByText('Daily backups · Off'));
  expect(screen.getByRole('button', { name: /Enable daily backups/ })).toBeDisabled();
  vi.mocked(open).mockResolvedValueOnce('/copies');
  fireEvent.click(screen.getByText('Choose destination folder'));
  await screen.findByText('/copies');
  expect(screen.queryByRole('button', { name: 'Create backup' })).toBeNull();
  expect(invokeCommand).toHaveBeenCalledTimes(1);
  fireEvent.click(screen.getByRole('button', { name: /Enable daily backups/ }));
  await screen.findByText(/Last verified/);
  expect(invokeCommand).toHaveBeenLastCalledWith('project_backup_schedule', {
    request: { source: '/book', project_id: 'id', action: 'enable', parent: '/copies' },
  });
  fireEvent.click(screen.getByText('Turn off daily backups'));
  await screen.findByText('Daily backups · Off');
  expect(invokeCommand).toHaveBeenLastCalledWith('project_backup_schedule', {
    request: { source: '/book', project_id: 'id', action: 'disable' },
  });
});

/** A late check for another project cannot change the displayed destination or issue a toast. */
it('rejects stale status and keeps a failed due copy retryable', async () => {
  vi.stubGlobal('__TAURI_INTERNALS__', {});
  let finish!: (value: unknown) => void;
  vi.mocked(invokeCommand)
    .mockReturnValueOnce(
      new Promise((resolve) => {
        finish = resolve;
      }),
    )
    .mockResolvedValueOnce({ ...enabled, error: 'Drive disconnected' })
    .mockResolvedValueOnce(enabled);
  const view = render(<Workspace />);
  view.rerender(<Workspace source="/new-book" />);
  expect(await screen.findByRole('alert')).toHaveTextContent('Drive disconnected');
  await act(async () => finish(off));
  expect(screen.getByText('Drive disconnected')).toBeVisible();
  fireEvent.click(screen.getByText('Retry check'));
  await waitFor(() => expect(screen.queryByRole('alert')).toBeNull());
  expect(notify).toHaveBeenCalledOnce();
  expect(invokeCommand).toHaveBeenLastCalledWith('project_backup_schedule', {
    request: { source: '/new-book', project_id: 'id', action: 'check' },
  });
});

/** An unavailable desktop command must leave the workspace and manual backups usable. */
it('keeps a missing status out of the workspace state', async () => {
  vi.stubGlobal('__TAURI_INTERNALS__', {});
  vi.mocked(invokeCommand).mockResolvedValue(null);
  render(<Workspace />);
  expect(await screen.findByRole('alert')).toHaveTextContent(/backup status/i);
  expect(screen.getByText('Choose destination folder')).toBeEnabled();
});

/** A long writing session must check again, but the timer stops on leaving the workspace. */
it('checks while open and stops checking on unmount', async () => {
  vi.stubGlobal('__TAURI_INTERNALS__', {});
  vi.useFakeTimers();
  vi.mocked(invokeCommand).mockResolvedValue(off);
  const view = render(<Workspace />);
  await act(async () => vi.advanceTimersByTimeAsync(15 * 60 * 1000));
  expect(invokeCommand).toHaveBeenCalledTimes(2);
  view.unmount();
  await act(async () => vi.advanceTimersByTimeAsync(15 * 60 * 1000));
  expect(invokeCommand).toHaveBeenCalledTimes(2);
});
