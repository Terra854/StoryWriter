/** Correlate page clocks with Chromium's renderer tasks, timers and frame pipeline.
 * Keep only timing metadata. Never persist a raw browser trace, DOM, URL, or manuscript. */
import type { Page } from '@playwright/test';

/** Key capture to first callback and subsequent frame. Times are page-relative milliseconds. */
export interface KeySample {
  input: number;
  start: number;
  first: number;
  second: number;
  visible: boolean;
  focused: boolean;
}

/** Simulated bridge duration, separate from actual filesystem or IPC latency. */
export interface Checkpoint {
  start: number;
  end: number;
}

/** Narrow projection of Chromium trace events that can safely be kept for local analysis. */
interface TraceEvent {
  name: string;
  ts: number;
  dur?: number;
  pid: number;
  tid: number;
  args?: { data?: { startTime?: number; timerId?: number; timeout?: number } };
}

const marker = 'storywriter-scheduling-clock';
const task = 'ThreadControllerImpl::RunTask';
const presentation = 'AnimationFrame::Presentation';
const wanted = new Set([
  marker,
  task,
  presentation,
  'BeginFrame',
  'DrawFrame',
  'FireAnimationFrame',
  'RequestAnimationFrame',
  'TimerInstall',
  'TimerFire',
  'Paint',
]);

/** Record only during the measured interval so setup, saving, and assertions cannot
 * inflate the renderer work attributed to a key. CDP trace collection is itself costly. */
export async function traceScheduling(page: Page) {
  const session = await page.context().newCDPSession(page);
  const events: TraceEvent[] = [];
  session.on('Tracing.dataCollected', ({ value }) => {
    // Playwright types this generic CDP payload as string dictionaries, although the
    // trace includes numeric timestamps and nested event data.
    for (const event of value as unknown as TraceEvent[]) {
      if (!wanted.has(event.name)) continue;
      const { name, ts, dur, pid, tid } = event;
      const { startTime, timerId, timeout } = event.args?.data ?? {};
      events.push({ name, ts, dur, pid, tid, args: { data: { startTime, timerId, timeout } } });
    }
  });
  await session.send('Tracing.start', {
    categories:
      '-*,blink.user_timing,devtools.timeline,toplevel,disabled-by-default-devtools.timeline.frame',
    transferMode: 'ReportEvents',
  });
  await page.evaluate((name) => window.performance.mark(name).startTime, marker);
  return async (keys: KeySample[], writes: Checkpoint[]) => {
    const completed = new Promise<void>((resolve) =>
      session.once('Tracing.tracingComplete', () => resolve()),
    );
    await session.send('Tracing.end');
    await completed;
    await session.detach();
    return summarizeTrace(events, keys, writes);
  };
}

/** Count time inside renderer main-thread tasks only once, even if tasks nest.
 * Uncovered time is outside these tasks, not evidence that the CPU was idle. */
function occupancy(events: { start: number; end: number }[], start: number, end: number) {
  let through = start;
  let occupied = 0;
  let longest = 0;
  for (const event of events) {
    if (event.start >= end) break;
    if (event.end <= start) continue;
    const until = Math.min(event.end, end);
    longest = Math.max(longest, until - Math.max(event.start, start));
    occupied += Math.max(0, until - Math.max(event.start, through));
    through = Math.max(through, until);
  }
  return { occupied, longest };
}

/** Show every long frame gap plus the worst pair, including evidence for or against
 * recovery work occupying the thread. Timer duration alone cannot identify a callback. */
function summarizeTrace(events: TraceEvent[], keys: KeySample[], writes: Checkpoint[]) {
  const clock = events.find((e) => e.name === marker);
  if (clock?.args?.data?.startTime == null) throw Error('Chromium omitted the page clock marker');
  const offset = clock.ts / 1000 - clock.args.data.startTime;
  const timeline = events
    .filter(
      (e) =>
        e.pid === clock.pid &&
        (e.tid === clock.tid || e.name === 'BeginFrame' || e.name === 'DrawFrame'),
    )
    .map((e) => ({
      name: e.name,
      start: e.ts / 1000 - offset,
      end: (e.ts + (e.dur ?? 0)) / 1000 - offset,
      timerId: e.args?.data?.timerId,
      timeout: e.args?.data?.timeout,
    }))
    .sort((a, b) => a.start - b.start);
  const tasks = timeline.filter((e) => e.name === task);
  const timers = new Map(
    timeline.filter((e) => e.name === 'TimerInstall').map((e) => [e.timerId, e]),
  );
  const fires = timeline.filter((e) => e.name === 'TimerFire');
  const worst = keys.reduce((a, b) => (a.second - a.start > b.second - b.start ? a : b));
  return {
    mainTasks: tasks.length,
    presentations: timeline.filter((e) => e.name === presentation).length,
    checkpoints: writes.map(({ start, end }) => {
      // A timer can enqueue a promise instead of writing inside the callback. Record the
      // nearest preceding candidate and the distance rather than assigning causality.
      const fire = fires.findLast(
        (e) => e.start <= start && [450, 2000].includes(timers.get(e.timerId)?.timeout ?? 0),
      );
      const install = timers.get(fire?.timerId);
      return {
        start,
        bridgeMs: end - start,
        timerMs: install?.timeout,
        scheduledAt: install?.start,
        firedAt: fire?.start,
        sinceFireMs: fire && start - fire.start,
      };
    }),
    gaps: keys
      .filter((k) => k === worst || k.second - k.first > 100 || k.first - k.start > 100)
      .map((key) => {
        const between = timeline.filter((e) => e.start >= key.first && e.start < key.second);
        const count = (name: string) => between.filter((e) => e.name === name).length;
        return {
          ...key,
          beforeFirst: occupancy(tasks, key.start, key.first),
          betweenFrames: occupancy(tasks, key.first, key.second),
          begin: count('BeginFrame'),
          drawn: count('DrawFrame'),
          painted: count('Paint'),
          presented: count(presentation),
          requested: count('RequestAnimationFrame'),
          callbacks: count('FireAnimationFrame'),
          checkpointOffsets: writes
            .filter((w) => w.start >= key.first && w.start < key.second)
            .map((w) => w.start - key.first),
        };
      }),
  };
}
