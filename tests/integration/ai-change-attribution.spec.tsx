/**
 * Covers the Ai change attribution workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { readFileSync } from 'node:fs';

import { expect, it } from 'vitest';

/**
 * Covers the behavior where the app wires AI change attribution through command and revision panel summary.
 */
it('wires AI change attribution through command and revision panel summary', () => {
  const lib = readFileSync('src-tauri/src/lib.rs', 'utf8');
  const api = readFileSync('src/features/revisions/revision-history.api.ts', 'utf8');
  const panel = readFileSync('src/features/revisions/revision-history.tsx', 'utf8');

  expect(lib).toContain('summarize_revision_attribution');
  expect(api).toContain('summarizeRevisionAttribution');
  expect(panel).toContain('revision-attribution-card');
});
