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
