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
}

/** Callers recheck the project, generation and conflict state when a timer fires. */
export function createAutosaveTimers(
  protect: (id: string, generation: number) => void,
  save: (id: string, generation: number) => void,
) {
  const clocks = new Map<string, Clock>();
  /** Cancel every scheduled callback when a tab is retired or explicitly discarded. */
  function remove(id: string) {
    const clock = clocks.get(id);
    if (!clock) return;
    window.clearTimeout(clock.idle);
    window.clearTimeout(clock.deadline);
    window.clearTimeout(clock.save);
    clocks.delete(id);
  }
  return {
    /** Unrelated renders and mode changes must not extend the draft deadline. */
    sync(id: string, generation: number, mode: SaveMode) {
      const previous = clocks.get(id);
      if (previous?.generation === generation && previous.mode === mode) return;
      const clock: Clock = previous ?? { generation, mode };
      clocks.set(id, clock);
      if (!previous || generation !== previous.generation) {
        clock.generation = generation;
        const checkpoint = () => {
          window.clearTimeout(clock.idle);
          window.clearTimeout(clock.deadline);
          clock.deadline = undefined;
          protect(id, clock.generation);
        };
        window.clearTimeout(clock.idle);
        clock.idle = window.setTimeout(checkpoint, 450);
        clock.deadline ??= window.setTimeout(checkpoint, 4000);
      }
      window.clearTimeout(clock.save);
      clock.mode = mode;
      if (mode === 'after-delay') clock.save = window.setTimeout(() => save(id, generation), 1000);
    },
    /** A focus boundary is a save trigger only for the selected mode. */
    blur(id: string) {
      const clock = clocks.get(id);
      if (clock?.mode === 'focus-change') save(id, clock.generation);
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
