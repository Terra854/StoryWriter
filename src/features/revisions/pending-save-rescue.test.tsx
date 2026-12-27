/** A blocked journal never authorizes replay or overwriting the existing project. */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { open } from '@tauri-apps/plugin-dialog';
import { invokeCommand } from '../../shared/api/tauriClient';
import { PendingSaveRescue } from './pending-save-rescue';

vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));
vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

it('retries a failed rescue and opens only a separately confirmed copy', async () => {
  vi.mocked(open).mockResolvedValue('outside');
  vi.mocked(invokeCommand)
    .mockRejectedValueOnce('Storage unavailable')
    .mockResolvedValueOnce('outside/rescue');
  const navigate = vi.fn();
  render(<PendingSaveRescue projectPath="original" onDismiss={vi.fn()} onOpenCopy={navigate} />);
  const copy = screen.getByRole('button', { name: 'Create rescue copy' });
  fireEvent.click(copy);
  expect((await screen.findByRole('alert')).textContent).toContain('Storage unavailable');
  fireEvent.click(copy);
  const jump = await screen.findByRole('button', { name: 'Open rescue copy' });
  expect(invokeCommand).toHaveBeenCalledWith('rescue_pending_save', {
    projectPath: 'original',
    destinationParent: 'outside',
  });
  expect(navigate).not.toHaveBeenCalled();
  fireEvent.click(jump);
  expect(navigate).toHaveBeenCalledWith('outside/rescue');
});
