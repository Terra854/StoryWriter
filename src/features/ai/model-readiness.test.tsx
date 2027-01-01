/** Verify profile-specific eligibility and model handoff without making a network request. */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { AssistantChatView } from './assistant-chat';
import { ModelConnectionProfilesView } from './model-connection-profiles';
import type { ModelProfile } from './model-connection-profiles.types';
import { modelReadiness } from './model-readiness';

/** Give the alternate destination a passing check to expose any implicit rerouting. */
const alternate: ModelProfile = {
  id: 'alternate',
  name: 'Alternate',
  model_service_address: 'https://example.invalid/v1',
  model_name: 'alternate-model',
  request_mode: 'chat',
  context_limit: 8192,
  temperature_defaults: { drafting: 0.8, editing: 0.4, analysis: 0.2 },
  structured_output_reliability: 'unknown',
  long_form_suitability: 'unknown',
  capability_notes: [],
  compatibility_status: 'passed',
  created_at: '',
  updated_at: '',
};

/** Saved profiles may be selected even with no connection test or a failing one. */
const local = {
  ...alternate,
  id: 'local',
  name: 'Local',
  model_name: 'local-model',
  model_service_address: 'http://127.0.0.1:8080/v1',
  compatibility_status: 'untested',
};

it.each([
  ['passed', true, true],
  ['warning', true, true],
  ['failed', false, false],
  ['untested', true, false],
] as const)('uses only the chosen profile when its test is %s', (status, chat, structured) => {
  const selected = { ...local, compatibility_status: status };
  for (const choice of [
    modelReadiness([alternate, selected], selected.id, alternate.id),
    modelReadiness([alternate, selected], null, selected.id),
  ]) {
    expect(choice.status).toBe(status);
    expect(choice.profile).toBe(selected);
    expect(choice.chat.allowed).toBe(chat);
    expect(choice.structured.allowed).toBe(structured);
    expect(choice.structured.reason).toMatch(structured ? /JSON/ : /Settings/);
  }
});

it('only infers a sole destination when both explicit IDs are absent', () => {
  expect(modelReadiness([local], null, null).profile).toBe(local);
  expect(modelReadiness([local, alternate], null, null).profile).toBeNull();
  for (const selection of [
    modelReadiness([alternate], 'deleted', alternate.id),
    modelReadiness([alternate], null, 'deleted'),
    modelReadiness([], 'deleted', alternate.id),
  ]) {
    expect(selection.profileId).toBe('deleted');
    expect(selection.profile).toBeNull();
    expect(selection.chat.allowed).toBe(false);
    expect(selection.structured.allowed).toBe(false);
  }
});

it('keeps warnings visible and distinguishes prompt JSON from native JSON mode', () => {
  const choice = modelReadiness([
    { ...alternate, supports_json_response_format: false, capability_warnings: ['Limited output'] },
  ]);
  expect(choice.status).toBe('warning');
  expect(choice.structured.allowed).toBe(true);
  expect(choice.structured.reason).toMatch(/through the prompt/i);
});

it.each(['migration_pending', 'unavailable'] as const)(
  'blocks both workflows with a %s API key even after a successful test',
  (credential_storage) => {
    const choice = modelReadiness([{ ...alternate, credential_storage }]);
    expect(choice.status).toBe('unavailable');
    expect(choice.chat.allowed).toBe(false);
    expect(choice.structured.allowed).toBe(false);
    expect(choice.chat.reason).toMatch(/API key/);
  },
);

/** Disable native events so this test only observes the question and its selected profile ID. */
const assistant = {
  activeDocument: {
    story_id: 'story',
    document_id: 'chapter',
    title: 'Chapter',
    content: 'One sentence.',
    word_count: 2,
    scene_count: 1,
    last_saved_at: null,
  },
  contextCandidates: [],
  messages: [],
  nativeProgressListener: false,
};

it('keeps failed or deleted models blocked until the author selects another destination', () => {
  const onAsk = vi.fn();
  const onSelect = vi.fn();
  const onOpen = vi.fn();
  const props = {
    ...assistant,
    selectedModelProfileId: local.id,
    onSelectedModelProfileChange: onSelect,
    onOpenModelProfiles: onOpen,
    onAsk,
  };
  const failed = { ...local, compatibility_status: 'failed' };
  const { rerender } = render(<AssistantChatView {...props} modelProfiles={[alternate, failed]} />);
  fireEvent.change(screen.getByLabelText('Ask assistant'), { target: { value: 'What next?' } });
  expect(screen.getByText('Failed · Test again')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Ask' })).toBeDisabled();
  fireEvent.click(screen.getByRole('button', { name: 'Test in Settings' }));
  expect(onOpen).toHaveBeenCalledWith(local.id);
  rerender(<AssistantChatView {...props} modelProfiles={[alternate]} />);
  expect(screen.getByText('Selected profile unavailable')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Ask' })).toBeDisabled();
  expect(onAsk).not.toHaveBeenCalled();
  expect(onSelect).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Assistant model profile' }));
  const other = screen.getByRole('option', { name: /Alternate.*passed/ });
  expect(other).toHaveFocus();
  fireEvent.click(other);
  expect(onSelect).toHaveBeenCalledWith(alternate.id);
  expect(screen.getByLabelText('Ask assistant')).toHaveValue('What next?');
});

it('allows approved chat with the untested choice while explaining the Continuity test', () => {
  const onAsk = vi.fn(() => new Promise<never>(() => {}));
  render(
    <AssistantChatView
      {...assistant}
      modelProfiles={[alternate, local]}
      selectedModelProfileId={local.id}
      onAsk={onAsk}
    />,
  );
  fireEvent.click(screen.getByText('Untested · Chat only'));
  expect(screen.getByText(/before running Continuity/)).toBeVisible();
  fireEvent.change(screen.getByLabelText('Ask assistant'), { target: { value: 'What next?' } });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));
  expect(onAsk).toHaveBeenCalledWith('What next?', [], local.id);
});

it('focuses only the requested test in Settings without triggering a probe', () => {
  const onTest = vi.fn();
  render(
    <ModelConnectionProfilesView
      profiles={[alternate, local]}
      focusProfileId={local.id}
      onSave={vi.fn()}
      onDelete={vi.fn()}
      onTest={onTest}
    />,
  );
  expect(screen.getByRole('button', { name: 'Test Local' })).toHaveFocus();
  expect(onTest).not.toHaveBeenCalled();
});
