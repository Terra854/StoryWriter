// Schedule private drafts and canonical saves on separate clocks for each dirty tab.
/** Only the acknowledged application preference controls canonical writes. */
export type SaveMode = 'off' | 'manual' | 'after-delay' | 'focus-change';

/** An idle deadline moves with each edit. The maximum time to a checkpoint never moves. */
interface Clock {
  generation: number;
  mode: SaveMode;
  idle?: number;
  deadline?: number;
  save?: number;
  deferred?: boolean;
  writing?: boolean;
  queued?: boolean;
}

/** Callers recheck the project, generation and conflict state when a timer fires. */
export function createAutosaveTimers(
  protect: (id: string, generation: number) => Promise<unknown> | void,
  save: (id: string, generation: number) => void,
) {
  const clocks = new Map<string, Clock>();
  let paused = false;
  /** Save All suspends project writes only. Recovery deadlines keep running during the batch. */
  function requestSave(id: string, clock: Clock) {
    if (paused) clock.deferred = true;
    else save(id, clock.generation);
  }
  /** Cancel every scheduled callback when a tab is retired or explicitly discarded. */
  function remove(id: string) {
    const clock = clocks.get(id);
    if (!clock) return;
    window.clearTimeout(clock.idle);
    window.clearTimeout(clock.deadline);
    window.clearTimeout(clock.save);
    clocks.delete(id);
  }
  /** Timer writes keep only the latest generation waiting behind a slow checkpoint.
   * Explicit Save All work still uses its own ordered, acknowledged queue. */
  function checkpoint(id: string, clock: Clock) {
    window.clearTimeout(clock.idle);
    window.clearTimeout(clock.deadline);
    clock.deadline = undefined;
    if (clock.writing) {
      clock.queued = true;
      return;
    }
    const work = protect(id, clock.generation);
    if (!work) return;
    clock.writing = true;
    const finish = () => {
      clock.writing = false;
      if (clock.queued && clocks.get(id) === clock) {
        clock.queued = false;
        checkpoint(id, clock);
      }
    };
    void work.then(finish, finish);
  }
  return {
    /** Hold elapsed timers and focus boundaries until the batch has been reconciled. */
    pause() {
      paused = true;
    },
    /** Replay each still-current trigger once. The caller rechecks conflicts and batch results. */
    resume() {
      paused = false;
      for (const [id, clock] of clocks) {
        if (!clock.deferred) continue;
        clock.deferred = false;
        save(id, clock.generation);
      }
    },
    /** Unrelated renders and mode changes must not extend the draft deadline. */
    sync(id: string, generation: number, mode: SaveMode, length = 0) {
      const previous = clocks.get(id);
      if (previous?.generation === generation && previous.mode === mode) return;
      const clock: Clock = previous ?? { generation, mode };
      clocks.set(id, clock);
      if (!previous || generation !== previous.generation) {
        clock.generation = generation;
        // Large buffers include a saved ancestor in each private write.
        const flush = () => checkpoint(id, clock);
        window.clearTimeout(clock.idle);
        clock.idle = window.setTimeout(flush, 450);
        clock.deadline ??= window.setTimeout(flush, length >= 500_000 ? 2000 : 1000);
      }
      window.clearTimeout(clock.save);
      clock.mode = mode;
      clock.deferred = false;
      if (mode === 'after-delay')
        clock.save = window.setTimeout(() => requestSave(id, clock), 1000);
    },
    /** A focus boundary is a save trigger only for the selected mode. */
    blur(id: string) {
      const clock = clocks.get(id);
      if (clock?.deadline !== undefined) checkpoint(id, clock);
      if (clock?.mode === 'focus-change') requestSave(id, clock);
    },
    remove,
    /** Drop timers for clean and closed documents after a workspace update. */
    retain(ids: Set<string>) {
      for (const id of clocks.keys()) if (!ids.has(id)) remove(id);
    },
    /** No timer from one project may address a same-named tab in another. */
    dispose() {
      for (const id of clocks.keys()) remove(id);
    },
  };
}
