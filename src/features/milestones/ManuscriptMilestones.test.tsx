/** Exercise snapshot choice, body inspection and guarded staging with synthetic IPC responses. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { createOpenDocumentTab } from '../editor/multiple-document-tabs.store';
import { reviewInlineAcceptance, stageInlineReview } from '../ai/inline-suggestion-review.store';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { ManuscriptMilestones } from './ManuscriptMilestones';
import { type MilestoneSuggestion, verifyMilestoneRestore } from './milestone-restore';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const ipc = vi.mocked(invokeCommand);
const workspace: ProjectWorkspace = {
  root_path: '/alias',
  resolved_root: '/physical',
  project_id: 'p',
  project_name: 'Book',
  active_story_id: 's',
  active_document_id: 'c',
  documents: [],
  stories: [
    {
      id: 's',
      name: 'Story',
      project_id: 'p',
      kind: 'novel',
      status: 'draft',
      display_order: 1,
      logline: '',
      timeline_anchor: null,
    },
  ],
};
const tab = createOpenDocumentTab({
  storyId: 's',
  documentId: 'c',
  title: 'Current title',
  content: 'New prose',
  diskVersion: 'v2',
});
const item = {
  id: 'source',
  name: 'First draft',
  created_at: '2026-10-01T00:00:00Z',
  chapter_count: 2,
  word_count: 8,
};
const inspection = {
  token: 'comparison',
  before: { id: 'c', title: 'Original', content: 'Old 🌊\r\n', disk_version: 'v1' },
  after: { id: 'c', title: tab.title, content: tab.content, disk_version: tab.diskVersion },
  diff: '-Old 🌊\r\n+New prose',
};

/** Use separate endpoints so tests cannot accidentally restore from a historic-to-historic diff. */
beforeEach(() => {
  ipc.mockReset().mockImplementation(async (_command, args) => {
    const request = args?.request as { action: string };
    switch (request.action) {
      case 'list':
        return { milestones: [item, { ...item, name: 'Later', id: 'other' }], damaged: 1 };
      case 'capture':
        return { ...item, name: 'After review', id: 'new', chapter_count: 1, word_count: 1 };
      case 'compare':
        return {
          token: 'comparison',
          chapters: [
            {
              id: 'c',
              title: tab.title,
              old_title: 'Original',
              change: 'changed',
              text_changed: true,
              renamed: true,
              reordered: true,
              old_position: 2,
              position: 1,
            },
            { id: 'gone', title: 'Removed chapter', change: 'removed' },
          ],
        };
      case 'inspect':
        return inspection;
      default:
        throw new Error('No restore command should be invoked');
    }
  });
});

/** Compare and inspect a saved chapter without applying it. */
async function inspect() {
  fireEvent.click(await screen.findByRole('button', { name: 'Compare' }));
  fireEvent.click(await screen.findByRole('button', { name: /Current title/ }));
  expect(await screen.findByLabelText('Text changes')).toHaveTextContent('Old 🌊');
}

it('sends only a milestone name and owner while explaining unsaved exclusions', async () => {
  const dirty = { ...tab, dirty: true, content: 'unsaved private prose' };
  render(
    <ManuscriptMilestones
      workspace={workspace}
      tabs={[dirty]}
      activeTab={dirty}
      onStage={vi.fn()}
      onClose={vi.fn()}
    />,
  );
  expect(await screen.findByText(/unreadable milestone/)).toBeVisible();
  expect(screen.getByText(/Unsaved or saving chapters/)).toHaveTextContent('Current title');
  fireEvent.change(screen.getByLabelText('Milestone name'), { target: { value: 'After review' } });
  fireEvent.click(screen.getByText('Capture saved story'));
  expect(await screen.findByText(/Captured “After review”/)).toBeVisible();
  expect(screen.getByRole('option', { name: /After review/ })).toHaveTextContent(
    /1 chapter · 1 word$/,
  );
  expect(ipc).toHaveBeenLastCalledWith('manuscript_milestones', {
    request: {
      project_path: '/alias',
      project_id: 'p',
      resolved_root: '/physical',
      story_id: 's',
      action: 'capture',
      name: 'After review',
    },
  });
  expect(JSON.stringify(ipc.mock.calls)).not.toContain('unsaved private prose');
  await inspect();
  expect(screen.queryByText('Stage chapter restore')).toBeNull();
});

it('compares two immutable checkpoints without offering a restore or sending a live buffer', async () => {
  const onStage = vi.fn();
  render(
    <ManuscriptMilestones
      workspace={workspace}
      tabs={[tab]}
      activeTab={tab}
      onStage={onStage}
      onClose={vi.fn()}
    />,
  );
  fireEvent.change(await screen.findByLabelText('Compare with'), { target: { value: 'other' } });
  await inspect();
  expect(screen.getByText(/Reordered 2/)).toHaveTextContent('Renamed from “Original”');
  expect(screen.getByText('Removed')).toBeVisible();
  expect(screen.queryByText('Stage chapter restore')).toBeNull();
  expect(ipc).toHaveBeenLastCalledWith('manuscript_milestones', {
    request: expect.objectContaining({ action: 'inspect', from_id: 'source', to_id: 'other' }),
  });
  expect(onStage).not.toHaveBeenCalled();
});

it('keeps later stories reachable and discloses a skipped line diff with both complete texts', async () => {
  ipc.mockResolvedValueOnce({ milestones: [], next: 'cursor', damaged: 0, oversized: 1 });
  render(
    <ManuscriptMilestones
      workspace={workspace}
      tabs={[tab]}
      activeTab={tab}
      onStage={vi.fn()}
      onClose={vi.fn()}
    />,
  );
  const more = await screen.findByText('Load more milestones');
  expect(screen.getByRole('alert')).toHaveTextContent('64 MiB');
  expect(screen.queryByText('No milestones yet for this story.')).toBeNull();
  fireEvent.click(more);
  fireEvent.click(await screen.findByRole('button', { name: 'Compare' }));
  expect(ipc).toHaveBeenNthCalledWith(2, 'manuscript_milestones', {
    request: expect.objectContaining({ action: 'list', after: 'cursor' }),
  });
  const chapter = await screen.findByRole('button', { name: /Current title/ });
  ipc.mockResolvedValueOnce({ ...inspection, diff: '', diff_omitted: true });
  fireEvent.click(chapter);
  expect(await screen.findByText(/50,000 lines/)).toBeVisible();
  expect(screen.getByText(/Milestone text · Original/)).toBeVisible();
  expect(screen.getByText(/Comparison text · Current title/)).toBeVisible();
  expect(screen.queryByText('Chapter text is identical.')).toBeNull();
});

it('rechecks on stage and acceptance, retaining exact CRLF, emoji and current title', async () => {
  const onStage = vi.fn().mockReturnValue(true);
  const onClose = vi.fn();
  render(
    <ManuscriptMilestones
      workspace={workspace}
      tabs={[tab]}
      activeTab={tab}
      onStage={onStage}
      onClose={onClose}
    />,
  );
  await inspect();
  fireEvent.click(screen.getByText('Stage chapter restore'));
  await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
  expect(onStage).toHaveBeenCalledOnce();
  const suggestion = onStage.mock.calls[0][0] as MilestoneSuggestion;
  expect(suggestion.workflow).toEqual('revision_history');
  expect(suggestion.title).toContain(item.name);
  expect(await verifyMilestoneRestore(suggestion, workspace, tab)).toBe(true);
  const staged = stageInlineReview(tab.content, suggestion, 'tab')!;
  expect(reviewInlineAcceptance(tab.content, staged, 'tab')).toMatchObject({
    status: 'accepted',
    content: inspection.before.content,
  });
  expect(reviewInlineAcceptance(tab.content + ' changed', staged, 'tab').status).toBe('invalid');
  expect(reviewInlineAcceptance(tab.content, staged, 'new tab').status).toBe('invalid');
  for (const stale of [
    { generation: 1 },
    { dirty: true },
    { diskVersion: 'new' },
    { undoLifetime: -1 },
  ])
    expect(await verifyMilestoneRestore(suggestion, workspace, { ...tab, ...stale })).toBe(false);
  expect(
    await verifyMilestoneRestore(suggestion, { ...workspace, resolved_root: '/moved' }, tab),
  ).toBe(false);
  ipc.mockRejectedValueOnce(new Error('External change'));
  expect(await verifyMilestoneRestore(suggestion, workspace, tab)).toBe(false);
  expect(tab.title).toBe('Current title');
  expect(tab.content).toBe('New prose');
});

it('invalidates identical prose after undo and keeps the editor untouched after a damaged reread', async () => {
  const onStage = vi.fn();
  const props = { workspace, tabs: [tab], activeTab: tab, onStage, onClose: vi.fn() };
  const { rerender } = render(<ManuscriptMilestones {...props} />);
  await inspect();
  rerender(<ManuscriptMilestones {...props} activeTab={{ ...tab, generation: 1 }} />);
  expect(screen.queryByText('Stage chapter restore')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: /Current title/ }));
  await screen.findByText('Stage chapter restore');
  ipc.mockRejectedValueOnce(new Error('Damaged source'));
  fireEvent.click(screen.getByText('Stage chapter restore'));
  expect(await screen.findByText(/Compare again before restoring/)).toBeVisible();
  expect(onStage).not.toHaveBeenCalled();
});
