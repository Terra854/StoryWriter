/** Exercise the real composer with synthetic assistant replies. No endpoint or project is used. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { it, expect, vi } from 'vitest';
import { AssistantChatView } from './assistant-chat';
import type { AssistantChatMessage, AssistantChatResponse } from './assistant-chat.types';
import {
  assistantConversationTurnsForRequest,
  assistantMessagesWithAssistant,
} from './assistant-chat.store';

const previous: AssistantChatMessage = {
  id: 'old',
  created_at: 'before',
  role: 'assistant',
  text: 'An earlier answer',
};
const props = {
  activeDocument: {
    story_id: 'story',
    document_id: 'chapter',
    title: 'Chapter',
    content: 'The bell rang.',
    word_count: 3,
    scene_count: 1,
  },
  nativeProgressListener: false,
  contextCandidates: [],
  messages: [previous],
};

/** Even plausible edits on a successful response may never be staged from advice. */
function reply(): AssistantChatResponse {
  return {
    assistant_message: { ...previous, id: 'answer', created_at: 'after', text: 'Weigh the cost.' },
    staged_edit: { originalText: 'rang', replacementText: 'tolled' },
    parsed_response: {
      status: 'success',
      metadata: {
        alternatives: [
          { title: 'Wait', idea: 'Stay inside', tradeoff: 'Lose time' },
          { title: 'Leave', idea: 'Travel east', tradeoff: 'Risk exposure' },
        ],
      },
    },
  } as unknown as AssistantChatResponse;
}

/** Ask using the controls available to the author. */
function send(button: string, question = 'Rewrite the entire chapter?') {
  fireEvent.change(screen.getByLabelText('Ask assistant'), { target: { value: question } });
  fireEvent.click(screen.getByRole('button', { name: button }));
}

it('compares provisional alternatives and reuses only the selected text after dismissal', async () => {
  const onAsk = vi.fn().mockResolvedValueOnce(reply()).mockResolvedValueOnce(null);
  const stage = vi.fn();
  render(<AssistantChatView {...props} onAsk={onAsk} onStagedEditProposal={stage} />);
  expect(screen.getByText(/History stays out by default/)).toBeTruthy();
  fireEvent.change(screen.getByLabelText('Assistant action'), { target: { value: 'explore' } });
  fireEvent.change(screen.getByLabelText('Creative focus'), { target: { value: 'motivation' } });
  send('Explore');
  await screen.findByRole('region', { name: 'Compare provisional alternatives' });
  expect(stage).not.toHaveBeenCalled();
  expect(onAsk.mock.calls[0][3]).toEqual({ action: 'explore', focus: 'motivation' });
  fireEvent.click(screen.getByRole('button', { name: 'Use option 2' }));
  fireEvent.click(screen.getByRole('button', { name: 'Dismiss option 1' }));
  expect(screen.queryByText('Stay inside')).toBeNull();
  expect(screen.getByRole('region', { name: 'Included prior text' }).textContent).toContain(
    'Travel east',
  );
  fireEvent.change(screen.getByLabelText('Assistant action'), { target: { value: 'ask' } });
  send('Ask', 'What does this cost?');
  await waitFor(() => expect(onAsk).toHaveBeenCalledTimes(2));
  expect(onAsk.mock.calls[1]).toEqual([
    'What does this cost?',
    [],
    null,
    {
      action: 'ask',
      focus: 'motivation',
      reuse: { label: 'Option 2', text: 'Leave\nTravel east\nTrade-off: Risk exposure' },
    },
  ]);
});

it('removes the attached option when dismissed and keeps provisional output out of history', async () => {
  const messages = assistantMessagesWithAssistant([previous], reply(), {
    action: 'explore',
    focus: 'scene',
  });
  expect(assistantConversationTurnsForRequest(messages)).toEqual([
    { role: 'assistant', text: previous.text },
  ]);
  render(<AssistantChatView {...props} messages={messages} onAsk={vi.fn()} />);
  fireEvent.click(screen.getByRole('button', { name: 'Use option 2' }));
  fireEvent.click(screen.getByRole('button', { name: 'Dismiss option 2' }));
  expect(screen.queryByRole('region', { name: 'Included prior text' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Use answer in follow-up' }));
  expect(screen.getByRole('region', { name: 'Included prior text' }).textContent).toContain(
    previous.text,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Remove prior text' }));
  expect(screen.queryByRole('region', { name: 'Included prior text' })).toBeNull();
});

it('treats Ask as advice even when the wording and model output both suggest an edit', async () => {
  const onAsk = vi.fn().mockResolvedValue(reply());
  const stage = vi.fn();
  render(<AssistantChatView {...props} onAsk={onAsk} onStagedEditProposal={stage} />);
  fireEvent.change(screen.getByLabelText('Assistant action'), { target: { value: 'ask' } });
  send('Ask');
  await screen.findByText('Weigh the cost.');
  expect(screen.queryByRole('button', { name: 'Review changes' })).toBeNull();
  expect(screen.queryByText('Stay inside')).toBeNull();
  expect(stage).not.toHaveBeenCalled();
  fireEvent.change(screen.getByLabelText('Assistant action'), { target: { value: 'revise' } });
  fireEvent.click(screen.getByRole('button', { name: 'Regenerate' }));
  await waitFor(() => expect(onAsk).toHaveBeenCalledTimes(2));
  expect(onAsk.mock.calls[1][3]).toEqual({ action: 'ask', focus: 'general' });
});

it('keeps failed selection questions editable without offering an unbound retry', async () => {
  const onAsk = vi.fn().mockRejectedValue(new Error('stale passage'));
  render(<AssistantChatView {...props} selectionAttached onAsk={onAsk} />);
  expect(screen.queryByRole('button', { name: 'Use answer in follow-up' })).toBeNull();
  send('Ask', 'Why here?');
  await screen.findByText(/stale passage/);
  expect(screen.queryByRole('button', { name: 'Retry' })).toBeNull();
  expect(screen.getByDisplayValue('Why here?')).toBeTruthy();
  expect(onAsk.mock.calls[0]).toEqual(['Why here?', [], null, { action: 'ask', focus: 'general' }]);
});

it('drops a selected answer when the source object is replaced, even with the same ID', () => {
  const onAsk = vi.fn();
  const view = render(<AssistantChatView {...props} onAsk={onAsk} onMessagesChange={vi.fn()} />);
  fireEvent.click(screen.getByRole('button', { name: 'Use answer in follow-up' }));
  expect(screen.getByRole('region', { name: 'Included prior text' })).toBeTruthy();
  view.rerender(
    <AssistantChatView
      {...props}
      messages={[{ ...previous, text: 'Replacement answer' }]}
      onAsk={onAsk}
      onMessagesChange={vi.fn()}
    />,
  );
  expect(screen.queryByRole('region', { name: 'Included prior text' })).toBeNull();
  expect(screen.queryByText(previous.text)).toBeNull();
});

it('preserves intent after an ordinary advice failure and ignores the newly selected action on retry', async () => {
  const onAsk = vi.fn().mockRejectedValueOnce(new Error('offline')).mockResolvedValueOnce(reply());
  const stage = vi.fn();
  render(<AssistantChatView {...props} onAsk={onAsk} onStagedEditProposal={stage} />);
  fireEvent.change(screen.getByLabelText('Assistant action'), { target: { value: 'ask' } });
  fireEvent.change(screen.getByLabelText('Creative focus'), { target: { value: 'plot' } });
  send('Ask');
  await screen.findByText(/offline/);
  fireEvent.change(screen.getByLabelText('Assistant action'), { target: { value: 'revise' } });
  fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
  await screen.findByText('Weigh the cost.');
  expect(onAsk.mock.calls[1][3]).toEqual({ action: 'ask', focus: 'plot' });
  expect(stage).not.toHaveBeenCalled();
});
