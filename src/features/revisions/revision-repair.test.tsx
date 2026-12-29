/** Damaged rows can be repaired without hiding healthy snapshots or mislabeling unverified history. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { RevisionHistoryView } from './revision-history';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

it('keeps old records visible while preserving a copy of damaged history', async () => {
  const target = {
    targetType: 'manuscript' as const,
    storyId: 's',
    documentId: 'd',
    title: 'First',
  };
  const revision = {
    id: 'old',
    source: 'autosave',
    word_count: 3,
    created_at: '2026-12-26T00:00:00Z',
    target_type: 'manuscript',
    target_id: 's/d',
  };
  vi.mocked(invokeCommand)
    .mockResolvedValueOnce({
      revisions: [revision],
      damaged_lines: [3, 7],
      manifest_version: 'fingerprint',
    })
    .mockRejectedValueOnce('offline')
    .mockResolvedValueOnce('revisions/repair/kept.jsonl')
    .mockResolvedValueOnce({ revisions: [revision], damaged_lines: [] })
    .mockRejectedValueOnce('offline');
  render(
    <RevisionHistoryView
      owner={{ project_id: 'uuid', resolved_root: '/resolved' }}
      projectPath="project"
      target={target}
      dirty={false}
      currentContent="Saved"
    />,
  );
  expect(await screen.findByText(/lines 3, 7/)).toBeTruthy();
  expect(screen.getByText(/Unverified legacy/)).toBeTruthy();
  expect(screen.getByText(/text only/i)).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Preview' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Preserve original and repair history' }));
  await waitFor(() =>
    expect(invokeCommand).toHaveBeenCalledWith('repair_revision_history', {
      owner: { project_id: 'uuid', resolved_root: '/resolved' },
      projectPath: 'project',
      expectedManifestVersion: 'fingerprint',
    }),
  );
  expect(await screen.findByText(/revisions\/repair\/kept.jsonl/)).toBeTruthy();
  await waitFor(() => expect(screen.queryByText(/lines 3, 7/)).toBeNull());
});
