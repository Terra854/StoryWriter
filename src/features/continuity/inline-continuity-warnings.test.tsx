/**
 * Tests Inline continuity warnings behavior for the continuity feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app continuity review frontend behavior for Inline Continuity Warnings.
 */
import { expect, it } from 'vitest';

import {
  buildInlineContinuityWarnings,
  inlineContinuityWarningByIssueId,
  inlineContinuityWarningClass,
} from './inline-continuity-warnings.store';
import type { ContinuityIssue } from './continuity-audit.types';

/**
 * Covers the behavior where the app projects only open ranged audit issues into inline warnings.
 */
it('projects only open ranged audit issues into inline warnings', () => {
  const issues: ContinuityIssue[] = [
    issue('late', { start: 12, end: 18 }),
    issue('missing-range', null),
    { ...issue('resolved', { start: 2, end: 6 }), status: 'resolved' },
    issue('early', { start: 0, end: 5 }),
  ];

  const result = buildInlineContinuityWarnings({
    documentId: 'chapter-1',
    content: 'Lyra leaves the Citadel.',
    issues,
  });

  expect(result.warnings.map((warning) => warning.issueId)).toEqual(['early', 'late']);
  expect(result.skippedIssueIds).toEqual(['missing-range', 'resolved']);
  expect(inlineContinuityWarningClass(result.warnings[0])).toBe('sev-warning');
  expect(inlineContinuityWarningByIssueId(result.warnings, 'late')?.range.start).toBe(12);
});

/** Both sides share one finding, while the intervening text stays unmarked. */
it('projects all cited passages under one issue and skips invalid locations', () => {
  const first = { start: 0, end: 5 };
  const result = buildInlineContinuityWarnings({
    documentId: 'chapter-1',
    content: 'Green then red',
    issues: [issue('colors', first)],
    evidence: {
      colors: [
        { section_id: 'a', ...first },
        { section_id: 'b', start: 11, end: 14 },
        { section_id: 'c', start: 20, end: 28 },
      ],
    },
  });
  expect(result.warnings.map((warning) => warning.range)).toEqual([first, { start: 11, end: 14 }]);
  expect(result.warnings.map((warning) => warning.issueId)).toEqual(['colors', 'colors']);
  expect(new Set(result.warnings.map((warning) => warning.id)).size).toBe(2);
});

/** Build an open finding for the active chapter. */
function issue(id: string, range: ContinuityIssue['range']): ContinuityIssue {
  return {
    id,
    document_id: 'chapter-1',
    range,
    severity: 'Warning',
    message: `${id} message`,
    related_entry_ids: ['entry_lyra'],
    related_fact_ids: [],
    suggested_action: 'Review the marked passage.',
    status: 'open',
  };
}
