/** Exercises durable settings acknowledgement separately from the writer's pending choices. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { SettingsModal } from '../../app/storywriter-ui/settings';
import { invokeCommand } from '../../shared/api/tauriClient';
import { SETTINGS_STORAGE_KEY } from './settings-management.api';
import { settingsStore, useAcknowledgedAutosave } from './settings-management.store';
import type { SettingsResponse, SettingsValues } from './settings-management.types';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

/** Keep model configuration and the last project as sentinels for accidental resets. */
function response(values: SettingsValues, warnings: string[] = []): SettingsResponse {
  return {
    settings: {
      ai_endpoint_url: 'https://example.invalid/v1',
      active_theme: 'dark',
      last_project_path: 'original',
      values: { 'privacy.localOnly': true, ...values },
    },
    warnings,
  };
}

/** Observe the runtime mode independently of the form's optimistic draft. */
function EditorMode() {
  return <span data-testid="actual">{useAcknowledgedAutosave()}</span>;
}

beforeEach(() => {
  vi.stubGlobal('__TAURI_INTERNALS__', {});
  vi.mocked(invokeCommand).mockReset();
  settingsStore.setState(settingsStore.getInitialState(), true);
  localStorage.setItem(
    SETTINGS_STORAGE_KEY,
    JSON.stringify({ 'general.autosave': 'after-delay', 'privacy.localOnly': false }),
  );
});
afterEach(() => {
  vi.unstubAllGlobals();
  localStorage.clear();
});

it('boots from native preferences, serializes rapid changes and applies normalized results', async () => {
  let acknowledge!: (value: SettingsResponse) => void;
  const transport = vi.mocked(invokeCommand);
  transport
    .mockResolvedValueOnce(response({ 'general.autosave': 'focus-change' }))
    .mockReturnValueOnce(
      new Promise<SettingsResponse>((resolve) => {
        acknowledge = resolve;
      }),
    )
    .mockResolvedValueOnce(
      response({ 'general.autosave': 'manual' }, ['Invalid choice corrected.']),
    );
  render(
    <>
      <EditorMode />
      <SettingsModal open onClose={() => {}} />
    </>,
  );
  const control = await screen.findByRole('combobox', { name: 'Autosave' });
  await waitFor(() => expect(screen.getByTestId('actual')).toHaveTextContent('focus-change'));
  fireEvent.change(control, { target: { value: 'off' } });
  fireEvent.change(control, { target: { value: 'after-delay' } });
  expect(transport).toHaveBeenCalledTimes(2);
  expect(screen.getByTestId('actual')).toHaveTextContent('focus-change');
  expect(screen.getByRole('status')).toHaveTextContent(/saving/i);
  await act(async () => acknowledge(response({ 'general.autosave': 'off' })));
  await waitFor(() => expect(transport).toHaveBeenCalledTimes(3));
  expect(transport.mock.calls[2][1]).toMatchObject({
    settings: {
      ai_endpoint_url: 'https://example.invalid/v1',
      last_project_path: 'original',
      values: { 'general.autosave': 'after-delay' },
    },
  });
  // A stale window cannot silently reverse a more recent Local-only change.
  expect(transport.mock.calls[2][1]).not.toMatchObject({
    settings: { values: { 'privacy.localOnly': expect.any(Boolean) } },
  });
  expect(screen.getByTestId('actual')).toHaveTextContent('manual');
  expect(control).toHaveValue('manual');
  expect(screen.getByText(/Invalid choice corrected/)).toBeVisible();
});

it('waits for startup before publishing a menu preference and keeps the last queued choice', async () => {
  const transport = vi
    .mocked(invokeCommand)
    .mockResolvedValueOnce(response({ 'appearance.density': 'comfortable' }))
    .mockResolvedValueOnce(response({ 'appearance.density': 'compact' }));
  const store = settingsStore.getState();
  store.initialize({});
  store.edit({ 'appearance.density': 'spacious' });
  store.edit({ 'appearance.density': 'compact' });
  expect(transport).toHaveBeenCalledTimes(1);
  await waitFor(() => expect(transport).toHaveBeenCalledTimes(2));
  expect(transport.mock.calls[1][1]).toMatchObject({
    settings: { values: { 'appearance.density': 'compact' } },
  });
  expect(settingsStore.getState().acknowledged?.values['appearance.density']).toBe('compact');
});

it('never reads a stale browser value on native failure and offers a visible retry', async () => {
  const transport = vi.mocked(invokeCommand);
  transport
    .mockRejectedValueOnce(new Error('Cannot read settings'))
    .mockResolvedValueOnce(response({ 'general.autosave': 'off' }))
    .mockRejectedValueOnce(new Error('Permission denied'))
    .mockResolvedValueOnce(response({ 'general.autosave': 'focus-change' }));
  render(
    <>
      <EditorMode />
      <SettingsModal open onClose={() => {}} />
    </>,
  );
  expect(await screen.findByRole('alert')).toHaveTextContent(/Cannot read settings/);
  expect(screen.getByTestId('actual')).toHaveTextContent('manual');
  fireEvent.click(screen.getByRole('button', { name: /retry/i }));
  await waitFor(() => expect(screen.getByTestId('actual')).toHaveTextContent('off'));
  fireEvent.change(screen.getByRole('combobox', { name: 'Autosave' }), {
    target: { value: 'focus-change' },
  });
  expect(await screen.findByRole('alert')).toHaveTextContent(/Permission denied/);
  expect(screen.getByTestId('actual')).toHaveTextContent('off');
  fireEvent.click(screen.getByRole('button', { name: /retry/i }));
  await waitFor(() => expect(screen.getByTestId('actual')).toHaveTextContent('focus-change'));
  expect(screen.queryByRole('alert')).toBeNull();
});

it('identifies the active privacy choice after a denied write and lets the author discard it', async () => {
  vi.mocked(invokeCommand)
    .mockResolvedValueOnce(response({ 'privacy.localOnly': false }))
    .mockRejectedValueOnce(new Error('Read-only settings'));
  render(<SettingsModal open onClose={() => {}} />);
  fireEvent.click(screen.getByRole('button', { name: /privacy/i }));
  const choice = await screen.findByRole('switch', { name: /local-only/i });
  fireEvent.click(choice);
  expect(await screen.findByRole('alert')).toHaveTextContent('Read-only settings');
  expect(screen.getByText(/Local-only is still off/i)).toBeVisible();
  fireEvent.click(screen.getByRole('button', { name: /discard pending/i }));
  expect(choice).not.toBeChecked();
  expect(screen.queryByRole('alert')).toBeNull();
});

it('does not offer unimplemented network, audit, backup or shortcut operations', async () => {
  vi.mocked(invokeCommand).mockResolvedValue(response({ 'general.autosave': 'off' }));
  render(<SettingsModal open onClose={() => {}} />);
  fireEvent.click(screen.getByRole('button', { name: /backup/i }));
  expect(screen.getByText(/scheduled backups/i)).toBeVisible();
  expect(screen.queryByRole('combobox')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: /privacy/i }));
  expect(await screen.findByRole('switch', { name: /local-only/i })).toBeChecked();
  expect(screen.queryByText(/send crash reports/i)).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: /keyboard/i }));
  expect(screen.queryByRole('button', { name: /change/i })).toBeNull();
  expect(screen.queryByText('Split editor')).toBeNull();
  expect(screen.getByText('Save document')).toBeVisible();
});
