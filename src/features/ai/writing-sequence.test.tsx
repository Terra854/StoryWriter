/** Prove that private directions never travel with another step or cross chapter, story or project boundaries. */
import { useState } from 'react';
import { act, cleanup, fireEvent, render, renderHook, screen } from '@testing-library/react';
import { beforeEach, afterEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { WritingSequence } from './writing-sequence';
import { WritingBrief, type WritingDirections } from './writing-brief';
import { useWritingDrafts, freshWritingDraft } from './writing-drafts';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const workspace = {
  project_id: 'p',
  root_path: 'folder',
  resolved_root: 'original',
} as ProjectWorkspace;
const api = vi.mocked(invokeCommand);
const review = vi.fn<(directions: WritingDirections) => void>();

// jsdom does not implement the browser's top-layer dialog transitions.
const proto = window.HTMLDialogElement.prototype;
const originalShow = Object.getOwnPropertyDescriptor(proto, 'showModal');
const originalClose = Object.getOwnPropertyDescriptor(proto, 'close');
beforeEach(() => {
  api.mockReset();
  review.mockReset();
  Object.defineProperty(proto, 'showModal', {
    configurable: true,
    value: function (this: typeof proto) {
      this.open = true;
    },
  });
  Object.defineProperty(proto, 'close', {
    configurable: true,
    value: function (this: typeof proto) {
      this.open = false;
    },
  });
});
afterEach(() => {
  cleanup();
  for (const [key, original] of [
    ['showModal', originalShow],
    ['close', originalClose],
  ] as const) {
    if (original) Object.defineProperty(proto, key, original);
    else Reflect.deleteProperty(proto, key);
  }
});

/** Simulate just the shell's target selection and handoff to approval, never a model call. */
function Editor({
  story = 's',
  blocked,
  canCapture = true,
}: {
  story?: string;
  blocked?: string;
  canCapture?: boolean;
}) {
  const drafts = useWritingDrafts(workspace, 'session', story, 'chapter');
  const [stepId, setStepId] = useState('');
  const draft = drafts.draft(true, stepId);
  return (
    <>
      <button onClick={() => drafts.show(true)}>Draft in steps</button>
      {drafts.open && (
        <WritingSequence
          value={drafts.value}
          update={drafts.update}
          workspace={workspace}
          storyId={story}
          title="Harbor"
          blocked={blocked}
          onClose={() => drafts.show(false)}
          onReview={(id) => {
            if (!canCapture) return false;
            setStepId(id);
            drafts.show(false);
            return true;
          }}
        />
      )}
      {stepId && draft && (
        <WritingBrief
          initialDraft={draft}
          selected=""
          stepNumber={1}
          location="Harbor"
          onDraft={(value) => drafts.edit(true, stepId, value)}
          guides={() => null}
          onCancel={() => setStepId('')}
          onReview={(directions) => {
            review(directions);
            setStepId('');
          }}
        />
      )}
    </>
  );
}

/** Use accessible names, including the per-step ordinal, to verify keyboard-visible intent. */
function press(name: string) {
  fireEvent.click(screen.getByRole('button', { name }));
}
function fill(label: string, value: string) {
  fireEvent.change(screen.getByLabelText(label), { target: { value } });
}

it('copies one saved beat, preserves an editable step, and reviews only that step without advancing', async () => {
  api.mockResolvedValue({
    version: 'v1',
    data: {
      overviews: [{ ending: 'SECRET ending' }],
      tracks: [
        {
          story_id: 's',
          title: 'Journey',
          intent: 'SECRET arc',
          beats: [
            { title: 'Land', notes: 'Approach the pier' },
            { title: 'Depart', notes: 'SECRET later' },
          ],
        },
        { story_id: 'other', title: 'Other', beats: [{ title: 'Foreign beat', notes: 'SECRET' }] },
      ],
    },
  });
  render(<Editor />);
  press('Draft in steps');
  expect(api).not.toHaveBeenCalled();
  press('Choose saved beat');
  await screen.findByLabelText('Saved planning beat');
  expect(api).toHaveBeenCalledWith('read_planning', {
    owner: { project_path: 'folder', resolved_root: 'original', project_id: 'p' },
  });
  expect(screen.queryByText(/Foreign beat/)).toBeNull();
  fill('Saved planning beat', '0');
  press('Copy beat into directions');
  expect(screen.getByLabelText('Step directions')).toHaveValue('Land\nApproach the pier');
  press('Add step');
  fill('Step directions', 'SECRET second step');
  press('Add step');
  press('Review step 1 at cursor');
  fill('Writing brief', 'Pause at the pier.');
  fill('Maximum words', '88');
  fireEvent.click(screen.getByLabelText('Include preceding prose from this scene'));
  press('Cancel');
  expect(review).not.toHaveBeenCalled();
  press('Draft in steps');
  press('Review step 1 at cursor');
  expect(screen.getByLabelText('Writing brief')).toHaveValue('Pause at the pier.');
  expect(screen.getByLabelText('Include preceding prose from this scene')).not.toBeChecked();
  press('Review request');
  expect(review).toHaveBeenCalledTimes(1);
  expect(review.mock.calls[0][0]).toMatchObject({
    workflow: 'continue',
    maxWords: 88,
    excerpt: 'selection',
    instruction: expect.stringContaining('Pause at the pier.'),
  });
  expect(JSON.stringify(review.mock.calls)).not.toMatch(/SECRET|Foreign beat|Approach the pier/);
  press('Draft in steps');
  expect(screen.getByText('0 of 2 marked done')).toBeInTheDocument();
  press('Mark step 1 done');
  expect(screen.getByText('1 of 2 marked done')).toBeInTheDocument();
  expect(screen.queryByText('Review step 1 at cursor')).toBeNull();
  expect(api).toHaveBeenCalledTimes(1);
});

it('keeps unfinished input across dismissal, refuses a missing cursor or pending edit, and isolates stories', () => {
  const ui = render(<Editor canCapture={false} />);
  press('Draft in steps');
  fill('Step directions', 'Cross the river.');
  press('Add step');
  fill('Step directions', 'Unsaved directions');
  press('Review step 1 at cursor');
  expect(screen.getByRole('alert')).toHaveTextContent('place one cursor');
  press('Close and keep steps');
  ui.rerender(<Editor story="different" />);
  press('Draft in steps');
  expect(screen.getByLabelText('Step directions')).toHaveValue('');
  expect(screen.queryByText('Review step 1 at cursor')).toBeNull();
  ui.rerender(<Editor blocked="Finish reviewing" />);
  press('Draft in steps');
  expect(screen.getByLabelText('Step directions')).toHaveValue('Unsaved directions');
  expect(screen.getByRole('button', { name: 'Review step 1 at cursor' })).toBeDisabled();
  press('Remove step 1');
  press('Keep step');
  expect(screen.getByText('0 of 1 marked done')).toBeInTheDocument();
  expect(review).not.toHaveBeenCalled();
});

it('keeps revised standalone directions after a late completion and drops them when the owner changes', () => {
  const view = renderHook(
    ({ project, chapter }) => useWritingDrafts(project, 'session', 's', chapter),
    { initialProps: { project: workspace, chapter: 'one' } },
  );
  const older = { ...freshWritingDraft, brief: 'older' };
  const newer = { ...freshWritingDraft, brief: 'new direction' };
  act(() => view.result.current.edit(true, undefined, older));
  const previous = view.result.current;
  act(() => view.result.current.edit(true, undefined, newer));
  act(() => previous.finish(true, older));
  expect(view.result.current.draft(true)).toBe(newer);
  view.rerender({ project: workspace, chapter: 'two' });
  expect(view.result.current.draft(true)).toBeUndefined();
  view.rerender({ project: workspace, chapter: 'one' });
  expect(view.result.current.draft(true)).toBe(newer);
  view.rerender({ project: { ...workspace, resolved_root: 'copy' }, chapter: 'one' });
  act(() => previous.edit(true, undefined, older));
  expect(view.result.current.draft(true)).toBeUndefined();
});

it('pages duplicate beat titles and only reviews a successor when explicitly chosen', async () => {
  api.mockResolvedValue({
    version: 'v1',
    data: {
      tracks: [
        {
          story_id: 's',
          title: 'Arc',
          beats: Array.from({ length: 61 }, (_, index) => ({
            title: 'Beat',
            notes: 'Distinct direction ' + index,
          })),
        },
      ],
    },
  });
  render(<Editor />);
  press('Draft in steps');
  press('Choose saved beat');
  await screen.findByText('Next beats');
  press('Next beats');
  fill('Saved planning beat', '60');
  press('Copy beat into directions');
  expect(screen.getByLabelText('Step directions')).toHaveValue('Beat\nDistinct direction 60');
  press('Add step');
  fill('Step directions', 'Second direction');
  press('Add step');
  press('Remove step 1');
  press('Confirm removal of step 1');
  press('Review step 1 at cursor');
  expect(screen.getByLabelText('Writing brief')).toHaveValue('Second direction');
  expect(review).not.toHaveBeenCalled();
});
