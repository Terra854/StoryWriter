// Exercise elapsed-time and generation boundaries without a desktop or a live clock.
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { createAutosaveTimers } from './autosave';

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

/** Separate spies make a private checkpoint distinguishable from a canonical write. */
function fixture() {
  const save = vi.fn();
  const protect = vi.fn();
  return { save, protect, timers: createAutosaveTimers(protect, save) };
}

it('keeps the newest edit protected under continuous typing and delays only the project save', () => {
  const { save, protect, timers } = fixture();
  for (let i = 1; i <= 20; i++) {
    timers.sync('a', i, 'after-delay');
    vi.advanceTimersByTime(250);
  }
  expect(protect).toHaveBeenCalledWith('a', 16);
  expect(save).not.toHaveBeenCalled();
  vi.advanceTimersByTime(750);
  expect(save).toHaveBeenCalledExactlyOnceWith('a', 20);
});

it.each(['off', 'manual', 'focus-change'] as const)(
  'protects every tab independently under %s',
  (mode) => {
    const { save, protect, timers } = fixture();
    timers.sync('a', 1, mode);
    timers.sync('b', 2, mode);
    vi.advanceTimersByTime(1500);
    expect(protect).toHaveBeenCalledTimes(2);
    expect(save).not.toHaveBeenCalled();
    timers.blur('b');
    expect(save.mock.calls).toEqual(mode === 'focus-change' ? [['b', 2]] : []);
  },
);

it('cancels stale work after switching mode, discarding or disposing a project', () => {
  const { save, protect, timers } = fixture();
  timers.sync('a', 1, 'after-delay');
  timers.sync('a', 1, 'manual');
  timers.sync('b', 2, 'after-delay');
  timers.remove('b');
  vi.advanceTimersByTime(1300);
  expect(protect.mock.calls).toEqual([['a', 1]]);
  timers.sync('a', 2, 'after-delay');
  timers.dispose();
  vi.runAllTimers();
  expect(save).not.toHaveBeenCalled();
  expect(protect).toHaveBeenCalledTimes(1);
});

it.each(['after-delay', 'focus-change'] as const)(
  'replays one due %s save after the batch without another edit',
  (mode) => {
    const { save, protect, timers } = fixture();
    timers.pause();
    timers.sync('a', 2, mode);
    timers.blur('a');
    timers.blur('a');
    vi.advanceTimersByTime(1500);
    expect(protect).toHaveBeenCalledExactlyOnceWith('a', 2);
    expect(save).not.toHaveBeenCalled();
    timers.resume();
    timers.resume();
    expect(save).toHaveBeenCalledExactlyOnceWith('a', 2);
  },
);

it('forgets deferred events when their generation, mode, or owner changes', () => {
  const { save, timers } = fixture();
  timers.pause();
  for (const id of ['edited', 'disabled', 'closed']) {
    timers.sync(id, 1, 'after-delay');
  }
  vi.advanceTimersByTime(1100);
  timers.sync('edited', 2, 'after-delay');
  timers.sync('disabled', 1, 'manual');
  timers.remove('closed');
  timers.resume();
  expect(save).not.toHaveBeenCalled();
  vi.advanceTimersByTime(1000);
  expect(save).toHaveBeenCalledExactlyOnceWith('edited', 2);
});

/** A delayed disk must not accumulate a chain of retained manuscript snapshots. */
it('coalesces slow writes, flushes manual drafts on blur and never saves them', async () => {
  let resolve!: () => void;
  const promise = new Promise<void>((done) => {
    resolve = done;
  });
  const slow = { promise, resolve };
  const protect = vi.fn().mockReturnValueOnce(slow.promise),
    save = vi.fn();
  const timers = createAutosaveTimers(protect, save);
  for (let i = 1; i <= 12; i++) {
    timers.sync('a', i, 'manual');
    vi.advanceTimersByTime(250);
  }
  expect(protect.mock.calls).toEqual([['a', 4]]);
  slow.resolve();
  await slow.promise;
  expect(protect.mock.calls).toEqual([
    ['a', 4],
    ['a', 12],
  ]);
  timers.sync('a', 13, 'manual');
  timers.blur('a');
  vi.runAllTimers();
  expect(protect).toHaveBeenCalledTimes(3);
  expect(save).not.toHaveBeenCalled();
});
it('limits continuous large draft writes to a two-second deadline', () => {
  const { timers, protect } = fixture();
  for (let i = 1; i <= 8; i++) {
    timers.sync('a', i, 'off', 990019);
    vi.advanceTimersByTime(250);
  }
  expect(protect.mock.calls).toEqual([['a', 8]]);
});
