/** Historical splices can restore blank sides, but never relocate onto a new draft. */
import { expect, it } from 'vitest';
import { revisionPreviewInlineSuggestion } from './revision-history.store';
import type { RevisionRecord } from './revision-history.types';
import { stageInlineReview, reviewInlineAcceptance } from '../ai/inline-suggestion-review.store';

const record = { id: 'r', summary: 'Before edit' } as RevisionRecord;

it.each([
  ['AB', 'AXB'],
  ['AXB', 'AB'],
  ['AB', 'A B'],
  ['😀', '😁'],
  ['Alpha', ''],
  ['A\nB', 'A\r\nB'],
  ['x\r\ny', 'x\ry'],
])('reviews the exact historical splice from %j to %j', (from, to) => {
  const diff = revisionPreviewInlineSuggestion(from, to, record)!;
  const staged = stageInlineReview(from, diff, 'tab')!;
  expect(staged).toBeTruthy();
  expect(reviewInlineAcceptance(from, staged, 'tab')).toEqual({ status: 'accepted', content: to });
  expect(reviewInlineAcceptance(from + '!', staged, 'tab')).toEqual({ status: 'invalid' });
  expect(reviewInlineAcceptance(from, staged, 'another')).toEqual({ status: 'invalid' });
  if (from === '😀') expect(diff.originalText).toBe('😀');
  if (to === 'A\r\nB') expect(diff.replacementText).toBe('\r\n');
});

it('does not accept a provider imitation of a local deletion', () => {
  const checked = revisionPreviewInlineSuggestion('AXB', 'AB', record)!;
  expect(stageInlineReview('AXB', JSON.parse(JSON.stringify(checked)), 'tab')).toBeNull();
});
