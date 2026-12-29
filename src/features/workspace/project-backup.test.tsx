/** Independent backup controls never claim that unsaved edits or credentials are copied. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { open } from '@tauri-apps/plugin-dialog';
import { invokeCommand } from '../../shared/api/tauriClient';
import { ProjectBackupDialog } from './project-backup';
import { StoryWriterHome } from '../../app/StoryWriterUI';

vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));
vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

/** Losing the original folder must never make the restore command unreachable. */
it('opens and closes restore from the Home File menu with the keyboard', async () => {
  render(
    <StoryWriterHome
      onOpenProject={vi.fn()}
      onOpenRecentProject={vi.fn()}
      onNewStory={vi.fn()}
      onRemoveRecentProject={vi.fn()}
    />,
  );
  const file = screen.getByRole('menuitem', { name: 'File' });
  file.focus();
  fireEvent.keyDown(file, { key: 'Enter' });
  const command = screen.getByRole('menuitem', { name: /^Restore project backup/ });
  command.focus();
  fireEvent.keyDown(command, { key: 'Enter' });
  const dialog = await screen.findByRole('dialog', { name: 'Restore a project backup' });
  fireEvent.keyDown(dialog, { key: 'Escape' });
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(file).toHaveFocus();
});

/** Show exclusions and wait for native verification before acknowledging anything. */
it('backs up saved work to a new folder and reports verified files', async () => {
  const close = vi.fn();
  render(
    <ProjectBackupDialog
      projectPath="/working"
      projectId="p"
      resolvedRoot="/resolved"
      dirty
      onClose={close}
    />,
  );
  expect(screen.getByText(/unsaved changes/i)).toBeInTheDocument();
  expect(screen.getByText(/credentials/i)).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Create backup' })).toBeDisabled();
  vi.mocked(open).mockResolvedValueOnce('/outside');
  fireEvent.click(screen.getByRole('button', { name: 'Choose destination folder' }));
  await screen.findByText('/outside');
  fireEvent.change(screen.getByLabelText('New folder name'), { target: { value: 'Winter 3' } });
  vi.mocked(invokeCommand).mockResolvedValueOnce({
    path: '/outside/Winter 3',
    files: 12,
    bytes: 333,
    project_id: 'p',
  });
  fireEvent.click(screen.getByRole('button', { name: 'Create backup' }));
  await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(/12 files/));
  expect(screen.getByRole('status')).toHaveTextContent('333 bytes');
  expect(invokeCommand).toHaveBeenCalledWith('create_project_backup', {
    request: {
      source: '/working',
      project_id: 'p',
      resolved_root: '/resolved',
      destination_parent: '/outside',
      folder_name: 'Winter 3',
    },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Close' }));
  expect(close).toHaveBeenCalledOnce();
});

/** Restoring from Home works after losing the original project and keeps a failed copy retryable. */
it('restores with no open project and retains valid choices on an occupied destination', async () => {
  const close = vi.fn();
  render(<ProjectBackupDialog onClose={close} />);
  vi.mocked(open).mockResolvedValueOnce('/backup').mockResolvedValueOnce('/new');
  fireEvent.click(screen.getByRole('button', { name: 'Choose backup folder' }));
  await screen.findByText('/backup');
  fireEvent.click(screen.getByRole('button', { name: 'Choose destination folder' }));
  await screen.findByText('/new');
  const input = screen.getByLabelText('New folder name');
  fireEvent.change(input, { target: { value: '../bad' } });
  expect(screen.getByRole('button', { name: 'Restore project' })).toBeDisabled();
  fireEvent.change(input, { target: { value: 'Recovered' } });
  vi.mocked(invokeCommand).mockRejectedValueOnce('Destination already exists.');
  fireEvent.click(screen.getByRole('button', { name: 'Restore project' }));
  expect(await screen.findByRole('alert')).toHaveTextContent('Destination already exists');
  expect(input).toHaveValue('Recovered');
  expect(invokeCommand).toHaveBeenCalledWith('restore_project_backup', {
    request: { source: '/backup', destination_parent: '/new', folder_name: 'Recovered' },
  });
  fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
  await waitFor(() => expect(close).toHaveBeenCalledOnce());
});
