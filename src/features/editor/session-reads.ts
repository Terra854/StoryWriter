/** Limit simultaneous desktop reads when restoring a large workspace. */
export async function readSessionTabs<T extends { id: string }, R>(
  tabs: readonly T[],
  activeId: string | null | undefined,
  read: (tab: T, index: number) => Promise<R>,
): Promise<R[]> {
  const queue = tabs.map((_, i) => i);
  const preferred = tabs.findIndex((t) => t.id === activeId);
  if (preferred > 0) queue.unshift(...queue.splice(preferred, 1));
  const results = new Array<R>(tabs.length);
  let cursor = 0;
  /** Claim an index synchronously before awaiting I/O. Results stay in persisted order. */
  async function worker() {
    while (cursor < queue.length) {
      const i = queue[cursor++];
      results[i] = await read(tabs[i], i);
    }
  }
  await Promise.all(Array.from({ length: Math.min(4, tabs.length) }, worker));
  return results;
}
