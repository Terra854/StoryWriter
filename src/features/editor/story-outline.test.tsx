/** Exercise the actual story navigation dialog with an isolated desktop boundary. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { StoryOutline } from './story-outline';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { createOpenDocumentTab, updateOpenDocumentTab } from './multiple-document-tabs.store';
vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

/** Same document ID in another story must never overlay the current owner. */
const workspace = {
  project_id: 'p',
  root_path: 'local',
  stories: [{ id: 's', name: 'Book' }],
  world_entries: [],
  timeline_events: [],
} as unknown as ProjectWorkspace;
const chapters = [
  { id: 'one', title: 'One', body: 'First\r\n---\r\nLast', version: 'v', records: [] },
  { id: 'two', title: 'Two', body: 'Other', version: 'v', records: [] },
  { id: 'three', title: 'Three', error: 'Unavailable', records: [] },
];

it('uses qualified drafts, counts empty edits once and opens the exact raw range', async () => {
  vi.mocked(invokeCommand).mockResolvedValue({ chapters, history: [] });
  const tab = createOpenDocumentTab({
    title: 'Two',
    storyId: 's',
    documentId: 'two',
    content: 'Other',
    diskVersion: 'v',
  });
  const other = createOpenDocumentTab({
    title: 'Other',
    storyId: 'else',
    documentId: 'one',
    content: 'Wrong',
  });
  const jump = vi.fn();
  const { rerender } = render(
    <StoryOutline
      workspace={workspace}
      storyId="s"
      tabs={[tab, other]}
      onJump={jump}
      onClose={vi.fn()}
    />,
  );
  expect(await screen.findByText(/3 words · 3 scenes/)).toBeVisible();
  rerender(
    <StoryOutline
      workspace={workspace}
      storyId="s"
      tabs={updateOpenDocumentTab([tab, other], tab.id, { content: '' })}
      onJump={jump}
      onClose={vi.fn()}
    />,
  );
  expect(screen.getByText(/2 words · 2 scenes/)).toBeVisible();
  expect(screen.getByText(/Unavailable/)).toBeVisible();
  fireEvent.click(screen.getByRole('button', { name: /Last/ }));
  await waitFor(() => expect(jump).toHaveBeenCalledWith('one', chapters[0].body, 12, 16));
  expect(invokeCommand).toHaveBeenCalledTimes(1);
});

/** Preview and cancellation are side-effect free, even with a background draft. */
it('checks the destination draft before offering a reviewed move', async () => {
  const publish = vi.fn();
  vi.mocked(invokeCommand)
    .mockReset()
    .mockResolvedValueOnce({ chapters, history: [] })
    .mockResolvedValue({
      token: 'token',
      changes: [{ id: 'one', title: 'One', before: 'First', after: 'Last', records: [] }],
    });
  const tab = createOpenDocumentTab({
    title: 'Two',
    storyId: 's',
    documentId: 'two',
    content: 'Other',
    diskVersion: 'v',
  });
  const props = { workspace, storyId: 's', onJump: vi.fn(), onClose: vi.fn(), onPublish: publish };
  const { rerender } = render(
    <StoryOutline {...props} tabs={updateOpenDocumentTab([tab], tab.id, { content: 'new' })} />,
  );
  fireEvent.click((await screen.findAllByRole('button', { name: 'Organize' }))[0]);
  fireEvent.change(screen.getByLabelText('Destination chapter'), { target: { value: 'two' } });
  fireEvent.click(screen.getByText('Review move'));
  expect(await screen.findByText(/Save or resolve changes/)).toBeVisible();
  expect(invokeCommand).toHaveBeenCalledTimes(1);
  rerender(<StoryOutline {...props} tabs={[tab]} />);
  fireEvent.click(screen.getByText('Review move'));
  await screen.findByText('Review scene change');
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(screen.getByLabelText('Destination chapter')).toHaveValue('two');
  expect(publish).not.toHaveBeenCalled();
});
