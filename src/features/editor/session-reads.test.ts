/** Restore the active tab first and retain original indices even when reads finish out of order. */
import { expect, it } from 'vitest';
import { readSessionTabs } from './session-reads';

it('limits parallel reads and preserves missing tabs and order', async () => {
  let active = 0,
    peak = 0;
  const starts: number[] = [];
  const tabs = Array.from({ length: 80 }, (_, i) => ({ id: String(i) }));
  const result = await readSessionTabs(tabs, '79', async (tab, i) => {
    starts.push(i);
    peak = Math.max(peak, ++active);
    if (i % 2) await Promise.resolve();
    await Promise.resolve();
    active--;
    return i === 15 ? null : tab.id;
  });
  expect(peak).toBe(4);
  expect(starts[0]).toBe(79);
  expect(result).toEqual(tabs.map((t, i) => (i === 15 ? null : t.id)));
});
