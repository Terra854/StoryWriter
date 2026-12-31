/** Exercise local proposal review and the exact manuscript submitted to undo history. */
import { fireEvent, render, within } from '@testing-library/react';
import { undo, redo } from '@codemirror/commands';
import { EditorView } from '@codemirror/view';
import { expect, it, vi } from 'vitest';
import { ManuscriptEditor } from '../../shared/components/ManuscriptEditor';
import { manuscriptSource } from '../../shared/components/manuscript-source';
import { joinedReview } from './replacement-joins';
import { ReplacementReview } from './replacement-review';
import { sourceSelectionRange } from './selection-ai-actions.store';
import {
  reviewInlineAcceptance,
  reviseInlineProposal,
  stageInlineReview,
} from './inline-suggestion-review.store';
import type { SelectionAiWorkflow } from './selection-ai-actions.types';

/** Build a genuine staged range without a provider, prompt or external project. */
function proposal(
  body: string,
  original: string,
  replacement: string,
  workflow: SelectionAiWorkflow = 'rewrite',
) {
  const start = body.indexOf(original);
  const hunk = {
    id: 'a',
    originalText: original,
    replacementText: replacement,
    rangeStart: start,
    rangeEnd: start + original.length,
    status: 'pending' as const,
  };
  return { ...hunk, workflow, title: 'Edit', explanation: '', hunks: [hunk] };
}

/** An interrupted correction stays with its exact reply. It cannot silently replace a new
 * proposal with identical provider IDs, and a failed restage must leave it editable. */
it('keeps unfinished local corrections on navigation and clears only after restaging', () => {
  const source = 'Mara ran.';
  const make = () => stageInlineReview(source, proposal(source, 'ran', 'walked'), 'tab')!;
  const first = make();
  const later = make();
  const revise = vi.fn().mockReturnValueOnce(false).mockReturnValueOnce(true);
  const view = (suggestion: typeof first) => (
    <ReplacementReview suggestion={suggestion} onRevise={revise} onConfirm={vi.fn()} />
  );
  const ui = render(view(first));
  fireEvent.click(ui.getByRole('button', { name: 'Edit replacement' }));
  fireEvent.change(ui.getByLabelText('Replacement text'), { target: { value: 'hurried' } });
  ui.rerender(view(later));
  expect(ui.queryByLabelText('Replacement text')).not.toBeInTheDocument();
  ui.rerender(view(first));
  expect(ui.getByLabelText('Replacement text')).toHaveValue('hurried');
  fireEvent.click(ui.getByText('Preview changes'));
  expect(ui.getByLabelText('Replacement text')).toHaveValue('hurried');
  fireEvent.click(ui.getByText('Preview changes'));
  expect(ui.queryByLabelText('Replacement text')).not.toBeInTheDocument();
  ui.rerender(view(later));
  ui.rerender(view(first));
  expect(ui.queryByLabelText('Replacement text')).not.toBeInTheDocument();
});

it.each([
  ['Mara ran home.', 'ran ', 'walked', 'walked ', 'Words'],
  ['Mara ran home.', ' ran', 'walked', ' walked', 'Words'],
  ['Mara ran. Next.', 'Mara ran', 'Mara walked.', 'Mara walked', 'punctuation'],
  ['He said “Now!”', 'Now', 'Go!”', 'Go', 'quotation'],
  ['Mara waited...', 'waited', 'paused.', 'paused', 'punctuation'],
  ['「行く。」', '行く', '進む。', '進む', 'punctuation'],
  ['Mara\r\nran.', 'Mara\r\n', 'Ali', 'Ali\r\n', 'Words'],
  ['“Now”', 'Now', '“Later”', 'Later', 'quotation'],
])(
  'preserves the original range and requests review for %j → %j',
  (body, original, replacement, correction, warning) => {
    for (const flow of ['rewrite', 'expand', 'condense'] as const) {
      const staged = stageInlineReview(body, proposal(body, original, replacement, flow), 'tab')!;
      const preview = staged[joinedReview]![0];
      expect(preview.before + preview.replacement + preview.after).toBe(
        body.replace(original, replacement),
      );
      expect(preview.warnings.join(' ')).toContain(warning);
      expect(preview.correction).toBe(correction);
      expect(reviewInlineAcceptance(body, staged, 'tab').status).toBe('warning');
      expect(reviewInlineAcceptance(body, staged, 'tab', staged)).toEqual({
        status: 'accepted',
        content: body.replace(original, replacement),
      });
      const corrected = reviseInlineProposal(staged, 'a', correction)!;
      expect(corrected.rangeStart).toBe(staged.rangeStart);
      expect(corrected.rangeEnd).toBe(staged.rangeEnd);
      expect(reviewInlineAcceptance(body, corrected, 'tab').status).toBe('changed');
      expect(
        reviewInlineAcceptance(body, stageInlineReview(body, corrected, 'tab')!, 'tab'),
      ).toEqual({
        status: 'accepted',
        content: body.replace(original, correction),
      });
    }
  },
);

it.each([
  ['Mara met Dr. Lane.', 'Dr.', 'Prof.'],
  ['Mara waited… Then.', 'waited', 'paused'],
  ['“Run!” she said.', 'Run', 'Fly'],
  ['「行く。」', '行く', '進む'],
])('keeps intentional punctuation untouched in %s', (body, original, replacement) => {
  const staged = stageInlineReview(body, proposal(body, original, replacement), 'tab')!;
  expect(staged[joinedReview]![0].warnings).toEqual([]);
  expect(reviewInlineAcceptance(body, staged, 'tab')).toEqual({
    status: 'accepted',
    content: body.replace(original, replacement),
  });
});

it('clips long surrounding passages without splitting a surrogate pair', () => {
  const near = 'x'.repeat(47);
  const body = 'a'.repeat(8192) + '🌊' + near + 'ran' + near + '🌊' + 'z'.repeat(8192);
  const staged = stageInlineReview(body, proposal(body, 'ran', 'walked'), 'tab')!;
  expect(staged[joinedReview]![0]).toMatchObject({ before: '🌊' + near, after: near + '🌊' });
});

it('keeps different dialogue marks reviewable without guessing what to strip', () => {
  const body = 'He said “Now!”';
  const staged = stageInlineReview(body, proposal(body, 'Now', 'Again?”'), 'tab')!;
  expect(staged[joinedReview]![0].warnings.join(' ')).toContain('quotation');
  expect(staged[joinedReview]![0].correction).toBeUndefined();
  expect(reviewInlineAcceptance(body, staged, 'tab', staged)).toEqual({
    status: 'accepted',
    content: 'He said “Again?”!”',
  });
});

it('rechecks both surrounding characters even when the selection and location are untouched', () => {
  const body = 'A ran. Next';
  const staged = stageInlineReview(body, proposal(body, 'ran', 'walked'), 'tab')!;
  for (const changed of ['A-ran. Next', 'A ran! Next']) {
    expect(reviewInlineAcceptance(changed, staged, 'tab', staged).status).toBe('changed');
  }
  const relocated = reviewInlineAcceptance('🌊 A ranhome.', staged, 'tab');
  expect(relocated.status).toBe('relocated');
  const modified = reviseInlineProposal(staged, 'a', 'walked.')!;
  expect(
    reviewInlineAcceptance(body, stageInlineReview(body, modified, 'tab')!, 'tab', staged).status,
  ).toBe('warning');
});

it('checks interacting adjacent replacements as a set and rechecks after revising one hunk', () => {
  const body = 'First second.';
  const first = proposal(body, 'First ', 'New ');
  const second = { ...proposal(body, 'second', 'part.').hunks[0], id: 'b' };
  // The first edit ends in punctuation and the second starts with it only after replacement.
  first.hunks[0].replacementText = 'New!';
  second.replacementText = '! Part';
  const staged = stageInlineReview(body, { ...first, hunks: [...first.hunks, second] }, 'tab')!;
  expect(staged[joinedReview]![1].before).toBe('New!');
  expect(reviewInlineAcceptance(body, staged, 'tab').status).toBe('warning');
  const revised = reviseInlineProposal(staged, 'a', 'New')!;
  const fresh = stageInlineReview(body, revised, 'tab')!;
  expect(reviewInlineAcceptance(body, fresh, 'tab', fresh)).toEqual({
    status: 'accepted',
    content: 'New! Part.',
  });
  expect(reviewInlineAcceptance(body.replace('second', 'gone'), fresh, 'tab', fresh).status).toBe(
    'invalid',
  );
});

it('edits only the proposal and preserves raw separators outside the manual change', () => {
  const body = 'Mara ran.';
  const staged = stageInlineReview(body, proposal(body, 'ran', 'ran\r\nthen\rleft.'), 'tab')!;
  const onRevise = vi.fn();
  const onConfirm = vi.fn();
  const ui = render(
    <ReplacementReview suggestion={staged} onRevise={onRevise} onConfirm={onConfirm} />,
  );
  fireEvent.click(ui.getByRole('button', { name: 'Edit replacement' }));
  const dialog = within(ui.getByRole('dialog'));
  fireEvent.change(dialog.getByRole('textbox'), { target: { value: 'ran\nand\nleft.' } });
  fireEvent.click(dialog.getByRole('button', { name: 'Preview changes' }));
  expect(onRevise).toHaveBeenCalledExactlyOnceWith('a', 'ran\r\nand\rleft.');
  expect(onConfirm).not.toHaveBeenCalled();
});

it('maps normalized editor text to raw UTF-16 and undoes the accepted correction byte for byte', () => {
  const body = '🌊\r\nMara ran home.\rNext.';
  const selection = {
    line: 2,
    column: 10,
    offset: 12,
    selectionStart: 8,
    selectionEnd: 12,
    selectedText: 'ran ',
    selectionRect: null,
  };
  expect(sourceSelectionRange(selection, body)).toEqual({ start: 9, end: 13, text: 'ran ' });
  expect(sourceSelectionRange(selection, body.replace('ran', 'sat'))).toBeNull();
  const staged = stageInlineReview(body, proposal(body, 'ran ', 'walked'), 'tab')!;
  const revised = reviseInlineProposal(staged, 'a', staged[joinedReview]![0].correction!)!;
  const acceptance = reviewInlineAcceptance(body, stageInlineReview(body, revised, 'tab')!, 'tab');
  if (acceptance.status !== 'accepted') throw new Error('Expected a new reviewed replacement');
  const props = { documentKey: 'review', onChange: vi.fn(), externalValueAddsToHistory: true };
  const ui = render(<ManuscriptEditor {...props} value={body} externalValueRevision={0} />);
  ui.rerender(<ManuscriptEditor {...props} value={acceptance.content} externalValueRevision={1} />);
  const view = EditorView.findFromDOM(ui.container.querySelector('.cm-content')!)!;
  expect(manuscriptSource(view.state)).toBe('🌊\r\nMara walked home.\rNext.');
  expect(undo(view)).toBe(true);
  expect(manuscriptSource(view.state)).toBe(body);
  expect(redo(view)).toBe(true);
  expect(manuscriptSource(view.state)).toBe(acceptance.content);
});
