/** Exercise project-session question ownership without connecting to a model or reading files. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import type { ComponentProps } from 'react';
import { expect, it, vi } from 'vitest';

import { DraftSession } from '../workspace/private-drafts';
import { AssistantChatView } from './assistant-chat';
import { AiPreviewCancelled } from './ai-operation';

/** All chapters deliberately have the same title, including matching IDs in other stories. */
function panel(
  session: DraftSession,
  onAsk: ComponentProps<typeof AssistantChatView>['onAsk'],
  story = 'A',
  chapter = '1',
) {
  const key = JSON.stringify([story, chapter]);
  return (
    <AssistantChatView
      key={key}
      activeDocument={{
        story_id: story,
        document_id: chapter,
        title: 'Opening',
        content: 'Manuscript',
        word_count: 1,
        scene_count: 1,
      }}
      conversationKey={key}
      draftSession={session}
      contextCandidates={[]}
      nativeProgressListener={false}
      messages={[]}
      onAsk={onAsk}
    />
  );
}

/** Keep resolution under test control while switching panels and typing another question. */
function pendingReview() {
  let finish!: () => void;
  let cancel!: () => void;
  const onAsk = vi.fn().mockReturnValue(
    new Promise((resolve, reject) => {
      finish = () =>
        resolve({ assistant_message: { id: 'answer', role: 'assistant', text: 'Reply' } });
      cancel = () => reject(new AiPreviewCancelled());
    }),
  );
  return { onAsk, finish, cancel };
}

const field = () => screen.getByLabelText('Ask assistant');
const type = (value: string) => fireEvent.change(field(), { target: { value } });
const ask = () => screen.getByRole('button', { name: 'Ask' });

it('keeps only the question per project, story and chapter across hidden panels', () => {
  const session = new DraftSession();
  const onAsk = vi.fn();
  const view = render(panel(session, onAsk));
  type('Private A1');
  fireEvent.change(screen.getByLabelText('Assistant action'), { target: { value: 'explore' } });
  view.rerender(<></>);
  expect(session.labels()).toEqual(['Unsent Assistant question']);
  view.rerender(panel(session, onAsk, 'A', '2'));
  expect(field()).toHaveValue('');
  type('Private A2');
  view.rerender(panel(session, onAsk, 'B'));
  expect(field()).toHaveValue('');
  type('Private B1');
  view.rerender(panel(session, onAsk));
  expect(field()).toHaveValue('Private A1');
  expect(ask()).toBeEnabled();
  view.rerender(panel(session, onAsk, 'A', '2'));
  expect(field()).toHaveValue('Private A2');
  view.rerender(panel(new DraftSession(), onAsk, 'A', '2'));
  expect(field()).toHaveValue('');
  expect(onAsk).not.toHaveBeenCalled();
});

it('restores cancelled review to its originating chapter even when that panel was unmounted', async () => {
  const session = new DraftSession();
  const { onAsk, cancel } = pendingReview();
  const view = render(panel(session, onAsk));
  type('  Keep this exact draft.\n');
  fireEvent.click(ask());
  expect(field()).toHaveValue('');
  view.rerender(panel(session, onAsk, 'B'));
  type('Only in B');
  await act(async () => cancel());
  expect(field()).toHaveValue('Only in B');
  view.rerender(panel(session, onAsk));
  expect(field()).toHaveValue('  Keep this exact draft.\n');
  expect(onAsk).toHaveBeenCalledWith('Keep this exact draft.', [], null);
});

it('isolates a late cancellation from an identically named reopened project', async () => {
  const { onAsk, cancel } = pendingReview();
  const view = render(panel(new DraftSession(), onAsk));
  type('Private to project one');
  fireEvent.click(ask());
  const replacement = new DraftSession();
  view.rerender(<></>);
  view.rerender(panel(replacement, onAsk));
  await act(async () => cancel());
  expect(field()).toHaveValue('');
  expect(replacement.labels()).toEqual([]);
});

it.each(['finish', 'cancel'] as const)('protects newer edits from a late %s', async (result) => {
  const session = new DraftSession();
  const review = pendingReview();
  const view = render(panel(session, review.onAsk));
  type('Submitted');
  fireEvent.click(ask());
  type('Newer');
  await act(async () => review[result]());
  expect(field()).toHaveValue('Newer');
  view.rerender(<></>);
  view.rerender(panel(session, review.onAsk));
  expect(field()).toHaveValue('Newer');
});

it('does not resurrect a cancelled retry as a new question', async () => {
  const session = new DraftSession();
  const { onAsk, cancel } = pendingReview();
  onAsk.mockRejectedValueOnce(new Error('No response'));
  render(panel(session, onAsk));
  type('Failed');
  fireEvent.click(ask());
  fireEvent.click(await screen.findByRole('button', { name: 'Retry' }));
  await act(async () => cancel());
  expect(field()).toHaveValue('');
  expect(session.labels()).toEqual([]);
});

it('revokes restoration after typing and deleting in a remounted panel', async () => {
  const session = new DraftSession();
  const { onAsk, cancel } = pendingReview();
  const view = render(panel(session, onAsk));
  type('Unsent');
  fireEvent.click(ask());
  view.rerender(<></>);
  view.rerender(panel(session, onAsk));
  type('Then erase');
  type('');
  await act(async () => cancel());
  expect(field()).toHaveValue('');
  expect(session.labels()).toEqual([]);
});

it('keeps a cancelled question separate from a suggestion arriving during review', async () => {
  const session = new DraftSession();
  const { onAsk, cancel } = pendingReview();
  const initial = panel(session, onAsk);
  const view = render(initial);
  type('Private draft');
  fireEvent.click(ask());
  view.rerender(
    <AssistantChatView
      key={initial.key}
      {...initial.props}
      selectionAttached
      focusComposerRevision={1}
      draftQuestion="Suggested question"
      draftQuestionRevision={1}
    />,
  );
  await act(async () => cancel());
  expect(field()).toHaveValue('Private draft');
  expect(screen.getByText('Suggested question')).toBeVisible();
  expect(ask()).toBeDisabled();
  expect(onAsk).toHaveBeenCalledTimes(1);
});

it('requires a choice when a new attachment or craft prompt meets a parked question', async () => {
  const session = new DraftSession();
  const onAsk = vi.fn();
  const consumed = vi.fn();
  const initial = panel(session, onAsk);
  const view = render(initial);
  type('Private');
  const attached = { ...initial.props, selectionAttached: true, focusComposerRevision: 1 };
  view.rerender(
    <AssistantChatView
      key={initial.key}
      {...attached}
      draftQuestion="Craft question"
      draftQuestionRevision={1}
      onDraftQuestionConsumed={consumed}
    />,
  );
  expect(consumed).toHaveBeenCalledWith(1);
  expect(field()).toHaveValue('Private');
  expect(screen.getByText('Craft question')).toBeVisible();
  expect(ask()).toBeDisabled();
  fireEvent.click(screen.getByRole('button', { name: 'Use my question' }));
  expect(ask()).toBeEnabled();
  view.rerender(<AssistantChatView key={initial.key} {...attached} focusComposerRevision={2} />);
  expect(ask()).toBeDisabled();
  type('Question for this passage');
  expect(ask()).toBeEnabled();
  view.rerender(
    <AssistantChatView
      key={initial.key}
      {...attached}
      focusComposerRevision={3}
      draftQuestion="Fresh question"
      draftQuestionRevision={2}
    />,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Replace draft with suggestion' }));
  await waitFor(() => expect(field()).toHaveValue('Fresh question'));
  expect(session.labels()).toEqual([]);
  view.rerender(<></>);
  view.rerender(initial);
  expect(field()).toHaveValue('');
  expect(onAsk).not.toHaveBeenCalled();
});
