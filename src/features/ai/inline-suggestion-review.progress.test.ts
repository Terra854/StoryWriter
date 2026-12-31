/** Reopen actual staged proposals after decisions, navigation and changes to repeated wording. */
import { expect, it } from 'vitest';
import {
  reviewInlineAcceptance,
  reviewInlineRejection,
  reviseInlineProposal,
  stageInlineReview,
} from './inline-suggestion-review.store';
import {
  bindReviewOrigin,
  ReviewProgress,
  reviewOutcome,
} from './inline-suggestion-review.progress';
import { joinedReview } from './replacement-joins';
import type {
  SelectionAiSuggestion,
  SelectionAiSuggestionHunk,
} from './selection-ai-actions.types';

/** Build drafts using the wire's exact source offsets and deliberately reused model IDs. */
function change(
  id: string,
  rangeStart: number,
  originalText: string,
  replacementText: string,
): SelectionAiSuggestionHunk {
  return {
    id,
    rangeStart,
    rangeEnd: rangeStart + originalText.length,
    originalText,
    replacementText,
    status: 'pending',
  };
}

/** Each successful response has independent ownership, even when its JSON is identical. */
function proposal(...hunks: SelectionAiSuggestionHunk[]): SelectionAiSuggestion {
  return {
    ...hunks[0],
    id: 'same-id',
    targetId: 'A',
    workflow: 'assistant_chat',
    title: 'Review',
    explanation: '',
    hunks,
  };
}

const body = 'A. B.';
const both = proposal(change('first', 0, 'A.', 'First.'), change('second', 3, 'B.', 'Second.'));

it('retains a rejected subset and the latest local correction without confusing two replies or tabs', () => {
  const session = new ReviewProgress();
  const first = bindReviewOrigin(both, body);
  const other = bindReviewOrigin(both, body);
  const staged = stageInlineReview(body, first, 'A')!;
  const result = reviewInlineRejection(body, staged, 'A', 'first');
  if (result.status !== 'rejected' || !result.remaining) throw Error('Expected the remaining edit');
  const revised = reviseInlineProposal(result.remaining, 'second', 'Last.')!;
  const pending = stageInlineReview(body, revised, 'A')!;
  session.remember(pending);
  session.remember(stageInlineReview(body, { ...both, targetId: 'B' }, 'B')!);
  expect(session.active('A')).toBe(pending);
  expect(session.reopen(first, 'B')).toBeNull();
  expect(session.reopen(first, 'A')?.hunks.map((h) => h.replacementText)).toEqual(['Last.']);
  expect(session.reopen(other, 'A')?.hunks).toHaveLength(2);
  session.finish(pending, 'rejected');
  expect(session.reopen(first, 'A')).toBeNull();
  expect(session.messages({ message: first }, 'A').message[reviewOutcome]).toBe('rejected');
  expect(session.active('B')?.hunks).toHaveLength(2);
  session.retain(new Set(['A']));
  expect(session.active('B')).toBeNull();
});

it('reopens accepted remainders at their adjusted raw positions and prevents reapplying a completed reply', () => {
  const session = new ReviewProgress();
  const original = bindReviewOrigin(both, body);
  const staged = stageInlineReview(body, original, 'A')!;
  const result = reviewInlineAcceptance(body, staged, 'A', undefined, 'first');
  if (result.status !== 'accepted' || !result.remaining) throw Error('Expected the remaining edit');
  session.remember(result.remaining);
  const next = session.reopen(original, 'A')!;
  expect(next.hunks).toHaveLength(1);
  expect(next.rangeStart).toBe('First. '.length);
  expect(reviewInlineAcceptance(result.content, next, 'A')).toMatchObject({
    status: 'accepted',
    content: 'First. Second.',
  });
  session.finish(next, 'accepted');
  expect(session.reopen(original, 'A')).toBeNull();
  expect(session.messages({ message: original }, 'newLifetime').message[reviewOutcome]).toBe(
    'unavailable',
  );
});

it('refuses to relocate a formerly duplicated passage onto the surviving occurrence, even before staging', () => {
  const source = 'Rain. Rain.';
  const edit = proposal(change('duplicate', 6, 'Rain.', 'Snow.'));
  const bound = bindReviewOrigin(edit, source);
  expect(stageInlineReview('Rain. Gone.', bound, 'A')).toBeNull();
  const staged = stageInlineReview(source, edit, 'A')!;
  expect(reviewInlineAcceptance('Rain. Gone.', staged, 'A').status).toBe('invalid');
  const initial = stageInlineReview(source, proposal(change('first', 0, 'Rain.', 'Snow.')), 'A')!;
  expect(reviewInlineAcceptance('Rain.', initial, 'A').status).toBe('invalid');
  // The remaining copy can have the very same short neighborhood at the old offset.
  const paragraph = 'Rain.' + ' A long pause.'.repeat(8);
  const identical = stageInlineReview(
    paragraph + paragraph,
    proposal(change('first', 0, 'Rain.', 'Snow.')),
    'A',
  )!;
  expect(reviewInlineAcceptance(paragraph, identical, 'A').status).toBe('invalid');
});

it('rebases a repeated occurrence only after an explicit partial decision', () => {
  const staged = stageInlineReview(
    'Rain. Rain.',
    proposal(change('a', 0, 'Rain.', 'Sunshine.'), change('b', 6, 'Rain.', 'Wind.')),
    'A',
  )!;
  const result = reviewInlineAcceptance('Rain. Rain.', staged, 'A', undefined, 'a');
  if (result.status !== 'accepted' || !result.remaining) throw Error('Missing pending occurrence');
  expect(reviewInlineAcceptance(result.content, result.remaining, 'A')).toMatchObject({
    status: 'accepted',
    content: 'Sunshine. Wind.',
  });
});

it('requires approval for repetitions introduced only by combining separate edits', () => {
  const repeated = 'Her hand found the cold iron gate.';
  const staged = stageInlineReview(
    body,
    proposal(change('a', 0, 'A.', repeated), change('b', 3, 'B.', repeated)),
    'A',
  )!;
  expect(staged[joinedReview]![0].warnings.join(' ')).toMatch(/similar wording/i);
  expect(staged[joinedReview]![0].individual?.warnings).toEqual([]);
  expect(reviewInlineAcceptance(body, staged, 'A').status).toBe('warning');
  expect(reviewInlineAcceptance(body, staged, 'A', staged)).toMatchObject({
    status: 'accepted',
    content: repeated + ' ' + repeated,
  });
  const partial = reviewInlineAcceptance(body, staged, 'A', undefined, 'a');
  if (partial.status !== 'accepted' || !partial.remaining)
    throw Error('First change alone was safe');
  expect(reviewInlineAcceptance(partial.content, partial.remaining, 'A').status).toBe('warning');
});
