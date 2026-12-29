/** World restoration must preview its scope, block dirty buffers and bind the visible version. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { RevisionHistoryView } from './revision-history';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

/** Exercise full and historical notes-only records through the same sidebar. */
it.each([true, false])('makes the restoration scope explicit (complete = %s)', async (complete) => {
  const target = { targetType: 'world_entry' as const, entryId: 'e', title: 'Nara' };
  const revision = {
    target_type: 'world_entry',
    entry_id: 'e',
    id: 'rev',
    source: 'manual',
    title: 'Nara',
    created_at: '2026-12-27T00:00:00Z',
    word_count: 1,
  };
  const details = { entry: { id: 'e' }, notes: 'Older notes' };
  const saved = vi.fn();
  vi.mocked(invokeCommand)
    .mockReset()
    .mockResolvedValueOnce({ revisions: [revision] })
    .mockRejectedValueOnce('unavailable')
    .mockResolvedValueOnce({
      revision,
      preview_token: 'reviewed',
      content: 'Older notes',
      world_snapshot: complete ? { metadata: '{"name":"Nara"}', raw_facts: '{"id":"old"}' } : null,
    })
    .mockResolvedValueOnce({ restored_world_entry: details });
  const props = {
    owner: { project_id: 'uuid', resolved_root: '/resolved' },
    projectPath: 'project',
    target,
    diskVersion: 'v',
    onWorldRestored: saved,
    currentContent: 'Current notes',
  };
  const ui = render(<RevisionHistoryView {...props} dirty />);
  fireEvent.click(await screen.findByRole('button', { name: 'Preview' }));
  const action = await screen.findByRole('button', {
    name: complete ? 'Restore complete entry' : 'Restore notes only',
  });
  expect(action.hasAttribute('disabled')).toBe(true);
  expect(
    screen.getByText(complete ? 'Complete world entry' : 'Legacy revision · Notes only'),
  ).toBeTruthy();
  ui.rerender(<RevisionHistoryView {...props} dirty={false} />);
  fireEvent.click(action);
  await waitFor(() => expect(saved).toHaveBeenCalledWith(details));
  expect(invokeCommand).toHaveBeenLastCalledWith('restore_revision', {
    owner: props.owner,
    previewToken: 'reviewed',
    expectedDiskVersion: 'v',
    request: {
      revision_id: 'rev',
      project_path: 'project',
      expected_current_content: 'Current notes',
    },
  });
});
