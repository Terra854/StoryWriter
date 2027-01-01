/**
 * Tests Inline continuity warnings behavior for the continuity feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app continuity review frontend behavior for Inline Continuity Warnings.
 */
import { expect, it } from 'vitest';
import { render } from '@testing-library/react';
import { InlineContinuityWarningSummary } from './inline-continuity-warnings';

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

/** Rust cites the saved text. CodeMirror displays each Windows newline as one unit. */
it('maps both ends of a multiline warning without changing the source citation', () => {
  const content = '🌙\r\nRed\r\nMoon.';
  const range = { start: 4, end: 13 };
  const { warnings } = buildInlineContinuityWarnings({
    documentId: 'chapter-1',
    content,
    issues: [issue('color', range)],
  });
  expect(warnings[0].range).toEqual({ start: 3, end: 11 });
  expect(warnings[0].sourceStart).toBe(4);
  expect(range).toEqual({ start: 4, end: 13 });
});

/** A located diagnostic cannot mark stale text, other chapters or arbitrary provider offsets. */
it('highlights only the exact local quote for an unsupported correction', () => {
  const source = {
    project_id: 'book',
    kind: 'manuscript' as const,
    story_id: 'a',
    document_id: 'chapter-1',
  };
  const local = {
    source,
    field: 'body',
    quote: 'red',
    start: 5,
    end: 8,
    version: 'v',
    before: 'Blue ',
    after: '',
    title: 'Title',
    story_name: 'A',
  };
  const foreign = {
    ...local,
    source: { ...source, document_id: 'other' },
    start: 0,
    end: 4,
    quote: 'Blue',
  };
  const diagnostic: ContinuityIssue = {
    ...issue('color', { start: 0, end: 4 }),
    story_id: 'a',
    verification: 'unverified',
    evidence: [local, foreign],
  };
  const inspect = (content: string) =>
    buildInlineContinuityWarnings({
      documentId: 'chapter-1',
      content,
      issues: [diagnostic],
      evidence: { color: [{ section_id: 'x', start: 0, end: 4 }] },
    }).warnings;
  expect(inspect('Blue red')).toEqual([
    expect.objectContaining({
      message: expect.stringContaining('Review only'),
      suggestedAction: null,
      range: { start: 5, end: 8 },
    }),
  ]);
  const summary = render(
    <InlineContinuityWarningSummary warning={inspect('Blue red')[0]} issue={diagnostic} />,
  );
  expect(summary.getByText('Model interpretation')).toBeVisible();
  expect(summary.getByText('Audit rating · Warning')).toBeVisible();
  expect(summary.queryByText(diagnostic.suggested_action!)).not.toBeInTheDocument();
  expect(inspect('Blue sky')).toEqual([]);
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
