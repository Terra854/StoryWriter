/** Exercise Home's actual store with delayed native calls, including startup and project transitions. */
import { beforeEach, expect, it, vi } from 'vitest';

import { listRecentProjects, removeRecentProject } from './start-from-home.api';
import { useStartFromHomeStore } from './start-from-home.store';
import type { StartFromHomeRecentProject } from './start-from-home.types';

vi.mock('./start-from-home.api', () => ({
  listRecentProjects: vi.fn(),
  removeRecentProject: vi.fn(),
}));

const state = useStartFromHomeStore.getState;
const list = vi.mocked(listRecentProjects);
const remove = vi.mocked(removeRecentProject);

/** Give each snapshot a distinguishable project identity without needing a filesystem. */
function project(name: string): StartFromHomeRecentProject {
  return {
    project_id: name,
    name,
    root_path: '/' + name,
    last_opened_at: '2026-12-31T10:00:00Z',
    last_active_story_id: null,
    last_active_document_id: null,
    last_workspace_mode: 'files',
    missing: false,
    word_count: 0,
    story_count: 1,
    active_branch: null,
  };
}

const previous = project('previous');
const opened = project('opened');

/** Resolve requests independently of their start order. */
function pending() {
  let resolve!: (value: StartFromHomeRecentProject[]) => void;
  let reject!: (error: Error) => void;
  const result = new Promise<StartFromHomeRecentProject[]>((done, fail) => {
    resolve = done;
    reject = fail;
  });
  return { result, resolve, reject };
}

/** Check the whole presentation together, including the absence of stale errors. */
function expectView(
  recentProjects: StartFromHomeRecentProject[],
  loading = false,
  error: string | null = null,
) {
  expect(state()).toMatchObject({ recentProjects, loading, error });
}

beforeEach(() => {
  vi.resetAllMocks();
  state().setRecentProjects([previous]);
});

it.each(['success', 'failure'])(
  'ignores late startup %s after the new project refresh',
  async (outcome) => {
    const startup = pending();
    list.mockReturnValueOnce(startup.result).mockResolvedValueOnce([opened, previous]);
    const original = state().loadRecentProjects();
    await state().loadRecentProjects();
    expectView([opened, previous]);
    if (outcome === 'success') startup.resolve([previous]);
    else startup.reject(new Error('stale startup error'));
    await original;
    expectView([opened, previous]);
  },
);

it('keeps the latest refresh busy when the old result arrives, then allows retry after failure', async () => {
  const first = pending();
  const second = pending();
  list.mockReturnValueOnce(first.result).mockReturnValueOnce(second.result);
  const original = state().loadRecentProjects();
  const latest = state().loadRecentProjects();
  first.resolve([]);
  await original;
  expectView([previous], true);
  second.reject(new Error('read failed'));
  await latest;
  expectView([previous], false, 'Error: read failed');
  list.mockResolvedValueOnce([opened]);
  const retry = state().loadRecentProjects();
  expectView([previous], true);
  await retry;
  expectView([opened]);
});

it('never resurrects an entry removed while the earlier snapshot was being probed', async () => {
  const stale = pending();
  list.mockReturnValueOnce(stale.result);
  remove.mockResolvedValueOnce([]);
  const refresh = state().loadRecentProjects();
  await state().removeRecentProjectEntry(previous.root_path);
  stale.resolve([previous]);
  await refresh;
  expectView([]);
});

it('keeps a newer removal failure visible when an older list succeeds', async () => {
  const stale = pending();
  list.mockReturnValueOnce(stale.result);
  remove.mockRejectedValueOnce(new Error('remove failed'));
  const refresh = state().loadRecentProjects();
  await expect(state().removeRecentProjectEntry(previous.root_path)).rejects.toThrow(
    'remove failed',
  );
  stale.resolve([]);
  await refresh;
  expectView([previous], false, 'Error: remove failed');
});

it.each(['success', 'failure'])(
  'a committed replacement supersedes a pending removal %s and its launch feedback',
  async (outcome) => {
    const old = pending();
    remove.mockReturnValueOnce(old.result);
    const removal = state().removeRecentProjectEntry(previous.root_path);
    state().setRecentProjects([opened]);
    expectView([opened]);
    if (outcome === 'failure') old.reject(new Error('wrong project'));
    else old.resolve([]);
    // App displays rejected removals as launch errors, even after a project switch.
    await expect(removal).resolves.toEqual([opened]);
    expectView([opened]);
  },
);

it('defers a refresh until the earlier removal commits and preserves that list on a read failure', async () => {
  const write = pending();
  remove.mockReturnValueOnce(write.result);
  list.mockRejectedValueOnce(new Error('refresh failed'));
  const removal = state().removeRecentProjectEntry(previous.root_path);
  const refresh = state().loadRecentProjects();
  expect(list).not.toHaveBeenCalled();
  write.resolve([]);
  await Promise.all([removal, refresh]);
  expect(list).toHaveBeenCalledOnce();
  expectView([], false, 'Error: refresh failed');
});

it('orders consecutive removals and preserves the first commit when the second fails', async () => {
  state().setRecentProjects([previous, opened]);
  const first = pending();
  const second = pending();
  remove.mockReturnValueOnce(first.result).mockReturnValueOnce(second.result);
  const a = state().removeRecentProjectEntry(previous.root_path);
  const b = state().removeRecentProjectEntry(opened.root_path);
  expect(remove).toHaveBeenCalledTimes(1);
  first.resolve([opened]);
  await a;
  expectView([opened], true);
  second.reject(new Error('second removal failed'));
  await expect(b).rejects.toThrow('second removal failed');
  expect(remove.mock.calls).toEqual([[previous.root_path], [opened.root_path]]);
  expectView([opened], false, 'Error: second removal failed');
});
