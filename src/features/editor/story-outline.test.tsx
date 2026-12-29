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
  resolved_root: '/physical',
  stories: [{ id: 's', name: 'Book' }],
  world_entries: [],
  timeline_events: [],
} as unknown as ProjectWorkspace;
const chapters = [
  { id: 'one', title: 'One', body: 'First\r\n---\r\nLast', version: 'v', records: [] },
  { id: 'two', title: 'Two', body: 'Other', version: 'v', records: [] },
  { id: 'three', title: 'Three', error: 'Unavailable', records: [] },
];

/** jsdom lacks pointer capture and layout. Provide only those two boundaries for hit testing. */
function drop(grip: HTMLElement, target: HTMLElement, after = false) {
  const hit = Object.getOwnPropertyDescriptor(document, 'elementFromPoint');
  Object.defineProperty(document, 'elementFromPoint', { configurable: true, value: () => target });
  const box = vi.spyOn(target, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 100, 40));
  const pointer = { button: 0, isPrimary: true, pointerId: 1, clientY: after ? 35 : 5 };
  grip.setPointerCapture = vi.fn();
  try {
    fireEvent.pointerDown(grip, pointer);
    fireEvent.pointerUp(grip, pointer);
  } finally {
    box.mockRestore();
    if (hit) Object.defineProperty(document, 'elementFromPoint', hit);
    else Reflect.deleteProperty(document, 'elementFromPoint');
  }
}

/** A lower-half drop uses the post-removal index. Dropping in place must do nothing. */
it('requests a forward reorder only when the final position changes', async () => {
  const invoke = vi
    .mocked(invokeCommand)
    .mockReset()
    .mockResolvedValueOnce({ chapters, history: [] })
    .mockResolvedValue({ token: 'checked', changes: [] });
  const publish = vi.fn();
  const { container } = render(
    <StoryOutline
      workspace={workspace}
      storyId="s"
      tabs={[]}
      onJump={vi.fn()}
      onClose={vi.fn()}
      onPublish={publish}
    />,
  );
  await screen.findByText(/3 words · 3 scenes/);
  const grip = container.querySelector<HTMLElement>('.scene-grip')!;
  const next = container.querySelectorAll<HTMLElement>('.scene-row')[1];
  drop(grip, next);
  expect(invoke).toHaveBeenCalledTimes(1);
  drop(grip, next, true);
  await screen.findByText('Review scene change');
  expect(invoke).toHaveBeenLastCalledWith('review_scene_change', {
    path: 'local',
    token: null,
    request: {
      project: 'p',
      resolvedRoot: '/physical',
      story: 's',
      guards: [{ id: 'one', version: 'v' }],
      action: { kind: 'move', index: 0, to: 1 },
    },
  });
  expect(publish).not.toHaveBeenCalled();
});

/** An empty destination still needs its own version and cannot become dirty during review. */
it('checks both versions for a dropped transfer and blocks a newly dirty destination', async () => {
  const invoke = vi
    .mocked(invokeCommand)
    .mockReset()
    .mockResolvedValueOnce({
      chapters: [chapters[0], { ...chapters[1], body: '', version: 'empty' }, chapters[2]],
    })
    .mockResolvedValue({ token: 'checked', changes: [] });
  const publish = vi.fn();
  const tab = createOpenDocumentTab({
    title: 'Two',
    storyId: 's',
    documentId: 'two',
    content: '',
    diskVersion: 'empty',
  });
  const props = { workspace, storyId: 's', onPublish: publish, onJump: vi.fn(), onClose: vi.fn() };
  const { container, rerender } = render(<StoryOutline {...props} tabs={[tab]} />);
  const empty = await screen.findByText('Empty chapter');
  const grip = container.querySelectorAll<HTMLElement>('.scene-grip')[1];
  drop(grip, screen.getByText('Unavailable'));
  expect(invoke).toHaveBeenCalledTimes(1);
  drop(grip, empty);
  await screen.findByText('Review scene change');
  expect(invoke).toHaveBeenLastCalledWith('review_scene_change', {
    path: 'local',
    token: null,
    request: {
      project: 'p',
      resolvedRoot: '/physical',
      story: 's',
      guards: [
        { id: 'one', version: 'v' },
        { id: 'two', version: 'empty' },
      ],
      action: { kind: 'move', index: 1, to: 0 },
    },
  });
  rerender(
    <StoryOutline
      {...props}
      tabs={updateOpenDocumentTab([tab], tab.id, { content: 'New work' })}
    />,
  );
  fireEvent.click(screen.getByText('Apply change'));
  expect(await screen.findByText(/Save or resolve changes in Two/)).toBeVisible();
  expect(publish).not.toHaveBeenCalled();
});

it('uses qualified drafts, counts empty edits once and opens the exact raw range', async () => {
  vi.mocked(invokeCommand).mockReset().mockResolvedValue({ chapters, history: [] });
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

/** A refresh supersedes slow pages and paging keeps raw scene indices and keyboard focus. */
it('bounds rows, reaches the final passage and loads history only on expansion', async () => {
  const jump = vi.fn();
  let finish!: (value: unknown) => void;
  const body = Array.from({ length: 2500 }, (_, i) => 'Passage ' + i).join('\r\n---\r\n');
  const invoke = vi
    .mocked(invokeCommand)
    .mockReset()
    .mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          finish = resolve;
        }),
    )
    .mockResolvedValueOnce({ chapters: [{ ...chapters[0], body }] })
    .mockResolvedValue({ history: [], warning: 'Damaged history' });
  const { container } = render(
    <StoryOutline workspace={workspace} storyId="s" tabs={[]} onJump={jump} onClose={vi.fn()} />,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Refresh' }));
  await screen.findByText(/2500 scenes/);
  finish({ chapters });
  expect(container.querySelectorAll('.scene-jump')).toHaveLength(50);
  fireEvent.click(screen.getByRole('button', { name: 'Last page' }));
  const last = await screen.findByRole('button', { name: /Passage 2499/ });
  expect(last).toHaveFocus();
  fireEvent.click(last);
  expect(jump).toHaveBeenCalledWith('one', body, body.indexOf('Passage 2499'), body.length);
  expect(invoke).toHaveBeenCalledTimes(2);
  fireEvent.click(screen.getByText('Scene history'));
  expect(await screen.findByText('Damaged history')).toBeVisible();
  expect(invoke).toHaveBeenLastCalledWith(
    'read_scene_history',
    expect.objectContaining({ offset: 0 }),
  );
});

/** Identical projected IDs across chapters require a reviewed repair before another edit. */
it('offers independent identities for copied scenes before allowing a move', async () => {
  const copied = { id: 'copied', plan: { title: 'Original' }, index: 0, prefix: 'First' };
  const invoke = vi
    .mocked(invokeCommand)
    .mockReset()
    .mockResolvedValueOnce({
      chapters: chapters.slice(0, 2).map((c) => ({ ...c, records: [copied] })),
    })
    .mockResolvedValue({ token: 'repair', changes: [] });
  render(
    <StoryOutline
      workspace={workspace}
      storyId="s"
      tabs={[]}
      onJump={vi.fn()}
      onClose={vi.fn()}
      onPublish={vi.fn()}
    />,
  );
  const repairs = await screen.findAllByRole('button', { name: 'Make scenes independent' });
  expect(repairs).toHaveLength(2);
  expect(screen.getAllByRole('button', { name: 'Organize' })[0]).toBeDisabled();
  fireEvent.click(repairs[1]);
  await screen.findByText('Review scene change');
  expect(invoke).toHaveBeenLastCalledWith(
    'review_scene_change',
    expect.objectContaining({
      request: expect.objectContaining({
        resolvedRoot: '/physical',
        action: { kind: 'separate' },
        guards: [{ id: 'two', version: 'v' }],
      }),
    }),
  );
});

/** A later edit blocks reversal but does not lock the author out of the archived plan. */
it('inspects verified history and stages an unassigned plan without reversing the chapter', async () => {
  const invoke = vi
    .mocked(invokeCommand)
    .mockReset()
    .mockResolvedValueOnce({ chapters })
    .mockResolvedValueOnce({
      history: [
        { id: 'group', kind: 'merge', created: 'Yesterday', owners: ['one'], versions: ['stale'] },
      ],
    })
    .mockResolvedValueOnce({
      plans: [{ owner: 'one', id: 'saved', plan: { title: 'Old synopsis' } }],
    })
    .mockResolvedValueOnce({ token: 'check', changes: [] });
  const publish = vi.fn();
  render(
    <StoryOutline
      workspace={workspace}
      storyId="s"
      tabs={[]}
      onJump={vi.fn()}
      onClose={vi.fn()}
      onPublish={publish}
    />,
  );
  fireEvent.click(await screen.findByText('Scene history'));
  fireEvent.click(await screen.findByRole('button', { name: 'Inspect plans' }));
  expect(await screen.findByText(/Old synopsis/)).toBeVisible();
  expect(screen.queryByRole('button', { name: 'Review reversal' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Recover as unassigned' }));
  await screen.findByText('Review scene change');
  expect(invoke).toHaveBeenLastCalledWith(
    'review_scene_change',
    expect.objectContaining({
      request: expect.objectContaining({
        action: { kind: 'recover_plan', group: 'group', record: 'saved' },
        guards: [{ id: 'one', version: 'v' }],
      }),
    }),
  );
  expect(publish).not.toHaveBeenCalled();
});
