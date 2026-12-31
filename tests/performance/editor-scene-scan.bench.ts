/** Isolate the per-edit scene and outline projection from renderer and frame scheduling.
 * Run with Vitest bench only. Normal correctness tests have no machine-time thresholds. */
import { bench } from 'vitest';
import { parseOutline } from '../../src/features/editor/outline-navigation.store';

for (const [name, newline] of [
  ['CRLF', '\r\n'],
  ['LF', '\n'],
  ['CR', '\r'],
]) {
  const source =
    'The winter ferry. ’' +
    ('A small brown dog ran past the open door today.\n\n'.repeat(10) + '---\n\n')
      .repeat(2000)
      .replaceAll('\n', newline);
  // Alternate immutable bodies of different lengths so the one-entry cache never hits.
  const bodies = [source, source + 'a'];
  let i = 0;
  bench('200k words, 2,000 separators, ' + name, () => {
    const next = i++ % 2;
    const outline = parseOutline(bodies[next]);
    if (outline.scenes.length !== 2000 + next || outline.items.length !== 2000)
      throw Error('The projection lost a scene or separator');
  });
}
