/** Exercise local change ownership, cursor authority and partial acceptance without inference. */
import { render } from '@testing-library/react';
import { EditorView } from '@codemirror/view';
import { expect, it, vi } from 'vitest';
import { ManuscriptEditor } from '../../shared/components/ManuscriptEditor';
import { insertionCursor } from './inline-suggestion-review.cursor';
import { decisionGroup } from './inline-suggestion-review.decisions';
import { inlineSuggestionReviewExtension } from './inline-suggestion-review.extension';
import {
  bindCursorInsertion,
  reviewInlineAcceptance,
  reviewInlineRejection,
  stageInlineReview,
} from './inline-suggestion-review.store';
import { joinedReview } from './replacement-joins';
import { ReplacementReview } from './replacement-review';
import { applyInlineSuggestion } from './selection-ai-actions.store';
import type {
  SelectionAiSuggestion,
  SelectionAiSuggestionHunk,
} from './selection-ai-actions.types';

/** Use raw UTF-16 coordinates, including any preceding emoji or CRLF pairs. */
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

/** A normal response cannot provide a local insertion proof. */
function proposal(...hunks: SelectionAiSuggestionHunk[]): SelectionAiSuggestion {
  return {
    ...hunks[0],
    id: 'review',
    title: 'Proposal',
    explanation: '',
    workflow: 'assistant_chat',
    hunks,
  };
}

const body = 'The bell rang quickly.';
const changes = proposal(
  change('noun', 4, 'bell', 'bronze chime'),
  change('verb', 9, 'rang quickly', 'tolled'),
);

it('carries evidence and rebases only surviving choices, even when the first changed length', () => {
  const evidence = { anchors: ['local'] };
  const withEvidence = { ...changes, editEvidence: evidence };
  const staged = stageInlineReview(body, withEvidence, 'chapter')!;
  const result = reviewInlineAcceptance(body, staged, 'chapter', undefined, 'noun');
  if (result.status !== 'accepted' || !result.remaining) throw new Error('Missing second choice');
  expect(result.content).toBe('The bronze chime rang quickly.');
  expect(result.remaining).toMatchObject({
    editEvidence: evidence,
    rangeStart: 17,
    originalText: 'rang quickly',
  });
  expect(result.remaining[joinedReview]?.[0].before).toBe('The bronze chime ');
  expect(
    reviewInlineAcceptance(result.content, result.remaining, 'chapter', undefined, 'noun').status,
  ).toBe('invalid');
  expect(
    reviewInlineAcceptance(result.content, result.remaining, 'chapter', undefined, 'verb'),
  ).toEqual({
    status: 'accepted',
    content: 'The bronze chime tolled.',
  });
  // Undoing the first change leaves the second proposal at a different location.
  expect(reviewInlineAcceptance(body, result.remaining, 'chapter').status).toBe('relocated');
  expect(
    reviewInlineAcceptance(result.content.replace('quickly', 'twice'), result.remaining, 'chapter')
      .status,
  ).toBe('invalid');
  expect(
    reviewInlineAcceptance(result.content.replace('chime ', 'chime-'), result.remaining, 'chapter')
      .status,
  ).toBe('changed');
  const rejected = reviewInlineRejection(body, staged, 'chapter', 'verb');
  expect(rejected).toMatchObject({
    status: 'rejected',
    remaining: { originalText: 'bell', rangeStart: 4 },
  });
  expect(staged.hunks).toHaveLength(2);
});

it('checks a repeated phrase that would be hidden by accepting both changes together', () => {
  const source = 'A reply. Mara shook her head.';
  const staged = stageInlineReview(
    source,
    proposal(
      change('one', 0, 'A reply', 'Mara shook her head'),
      change('two', 9, 'Mara shook her head', 'The bell rang'),
    ),
    'chapter',
  )!;
  expect(reviewInlineAcceptance(source, staged, 'chapter', undefined, 'one').status).toBe(
    'warning',
  );
  expect(reviewInlineAcceptance(source, staged, 'chapter')).toEqual({
    status: 'accepted',
    content: 'Mara shook her head. The bell rang.',
  });
  const deliberate = reviewInlineAcceptance(source, staged, 'chapter', staged, 'one');
  expect(deliberate).toMatchObject({
    status: 'accepted',
    content: 'Mara shook her head. Mara shook her head.',
  });
  const rejected = reviewInlineRejection(source, staged, 'chapter', 'two');
  if (rejected.status !== 'rejected' || !rejected.remaining)
    throw new Error('Expected a remaining choice');
  expect(reviewInlineAcceptance(source, rejected.remaining, 'chapter').status).toBe('warning');
});

it('labels inseparable continuity findings and applies only the chosen touching group', () => {
  const audited = stageInlineReview(
    body,
    { ...changes, auditIssues: [{ id: 'first' }, { id: 'second' }] },
    'tab',
  )!;
  const rendered = render(
    <ReplacementReview suggestion={audited} onConfirm={vi.fn()} onRevise={vi.fn()} />,
  );
  expect(rendered.getByRole('note')).toHaveTextContent('same manuscript evidence');
  expect(reviewInlineRejection(body, audited, 'tab', 'noun')).toEqual({
    status: 'rejected',
    remaining: null,
  });
  const source = 'ABC D';
  const staged = stageInlineReview(
    source,
    proposal(change('a', 0, 'A', 'X'), change('b', 1, 'BC', 'YZ'), change('c', 4, 'D', 'Q')),
    'tab',
  )!;
  expect(decisionGroup(staged, 'a').map((item) => item.id)).toEqual(['a', 'b']);
  expect(reviewInlineRejection('A BC D', staged, 'tab', 'a').status).toBe('changed');
  expect(reviewInlineAcceptance(source, staged, 'tab', undefined, 'b')).toMatchObject({
    status: 'accepted',
    content: 'XYZ D',
    remaining: { originalText: 'D' },
  });
  expect(reviewInlineRejection(source, staged, 'tab', 'a')).toMatchObject({
    status: 'rejected',
    remaining: { originalText: 'D' },
  });
});

it('warns about new neighbor overlap beyond the short preview and rechecks it on acceptance', () => {
  const passage = 'Mara shook her head and tucked the ticket inside.';
  const source = 'A line. ' + 'Another detail. '.repeat(12) + passage;
  const proposed = proposal(change('x', 0, 'A line', 'The captain shook her head and frowned'));
  const staged = stageInlineReview(source, proposed, 'tab')!;
  expect(staged[joinedReview]![0].warnings.join()).toContain('shook her head');
  expect(reviewInlineAcceptance(source, staged, 'tab').status).toBe('warning');
  expect(
    reviewInlineAcceptance(source.replace(passage, 'Smoke rose.'), staged, 'tab', staged).status,
  ).toBe('changed');
  const existing = 'Mara shook her head. Mara shook her head.';
  const smallEdit = proposal(change('x', 0, 'Mara shook her head', 'Slowly, Mara shook her head'));
  expect(stageInlineReview(existing, smallEdit, 'tab')![joinedReview]![0].warnings).toEqual([]);
  const distant = 'A line. ' + ' '.repeat(2048) + passage;
  expect(stageInlineReview(distant, proposed, 'tab')![joinedReview]![0].warnings).toEqual([]);
});

it('adapts generated LF to the local convention and warns when a Markdown block would join prose', () => {
  const source = 'Intro.\r\nNow.\r\n***\r\nNext.\nLast.';
  const input = proposal(change('a', 8, 'Now.\r\n', 'Here.\nNow.'));
  const staged = stageInlineReview(source, input, 'tab')!;
  expect(staged.replacementText).toBe('Here.\r\nNow.');
  expect(staged[joinedReview]![0].warnings.join()).toContain('Markdown');
  expect(reviewInlineAcceptance(source, staged, 'tab').status).toBe('warning');
  expect(reviewInlineAcceptance(source, staged, 'tab', staged)).toEqual({
    status: 'accepted',
    content: 'Intro.\r\nHere.\r\nNow.***\r\nNext.\nLast.',
  });
});

it.each([
  ['', 0, 'Opening', 'Opening'],
  ['Follow.', 0, 'Begin. ', 'Begin. Follow.'],
  ['🌊\r\nBefore. After.', 12, 'Next.\n', '🌊\r\nBefore. Next.\r\nAfter.'],
  ['End.', 4, ' Next.', 'End. Next.'],
])('binds a continuation at a fixed cursor in %j', (source, at, replacement, expected) => {
  const untrusted: SelectionAiSuggestion = {
    ...proposal(change('new', at, '', replacement)),
    workflow: 'continue',
  };
  expect(stageInlineReview(source, untrusted, 'tab', at, 8)).toBeNull();
  expect(applyInlineSuggestion(source, untrusted)).toBe(source);
  const bound = bindCursorInsertion(untrusted, source, at, 'tab', 8)!;
  const staged = stageInlineReview(source, { ...bound }, 'tab', at, 8)!;
  expect(staged).toBeTruthy();
  expect(reviewInlineAcceptance(source, staged, 'tab', undefined, undefined, at, 8)).toEqual({
    status: 'accepted',
    content: expected,
  });
  expect(
    reviewInlineAcceptance(source, staged, 'tab', undefined, undefined, at + 1, 8).status,
  ).toBe('invalid');
  expect(reviewInlineAcceptance(source, staged, 'tab', undefined, undefined, at, 9).status).toBe(
    'invalid',
  );
  expect(stageInlineReview(source, JSON.parse(JSON.stringify(bound)), 'tab', at, 8)).toBeNull();
  expect(stageInlineReview(source, bound, 'another', at, 8)).toBeNull();
  expect(stageInlineReview(source + '!', bound, 'tab', at, 8)).toBeNull();
});

it('rejects split Unicode, split CRLF, out-of-range or redirected cursor positions', () => {
  for (const at of [-1, 1, 3, 5]) {
    const input: SelectionAiSuggestion = {
      ...proposal(change('new', at, '', 'text')),
      workflow: 'continue',
    };
    expect(bindCursorInsertion(input, '🌊\r\n', at, 'tab')).toBeNull();
  }
  const source = 'same. '.repeat(100);
  const input: SelectionAiSuggestion = {
    ...proposal(change('new', 300, '', 'more. ')),
    workflow: 'continue',
  };
  expect(bindCursorInsertion(input, source, 306, 'tab')).toBeNull();
  const bound = bindCursorInsertion(input, source, 300, 'tab')!;
  expect(stageInlineReview('X' + source.slice(1), bound, 'tab', 300)).toBeNull();
});

it('keeps the raw caret on mounting an insertion widget and rejects a noncollapsed editor selection', () => {
  const source = '🌊\r\nNext.';
  const props = { documentKey: 'cursor-binding', onChange: vi.fn(), value: source };
  const ui = render(<ManuscriptEditor {...props} />);
  const view = EditorView.findFromDOM(ui.container.querySelector('.cm-content')!)!;
  view.dispatch({ selection: { anchor: 3 } });
  expect(insertionCursor(view, source)).toBe(4);
  const input: SelectionAiSuggestion = {
    ...proposal(change('new', 4, '', 'First. ')),
    workflow: 'continue',
  };
  const staged = stageInlineReview(
    source,
    bindCursorInsertion(input, source, 4, 'tab')!,
    'tab',
    4,
  )!;
  ui.rerender(
    <ManuscriptEditor
      {...props}
      extensions={inlineSuggestionReviewExtension(staged, { onAccept: vi.fn(), onReject: vi.fn() })}
    />,
  );
  expect(ui.container.querySelector('.cm-ai-diff-insert')).toHaveTextContent('First.');
  expect(insertionCursor(view, source)).toBe(4);
  view.dispatch({ selection: { anchor: 3, head: 4 } });
  expect(insertionCursor(view, source)).toBeNull();
});
