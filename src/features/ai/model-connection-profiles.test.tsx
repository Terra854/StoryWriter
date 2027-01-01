/**
 * Tests Model connection profiles behavior for the ai feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Model Connection Profiles.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ModelConnectionProfilesView } from './model-connection-profiles';
import {
  createDefaultModelProfileDraft,
  hasUsableModelProfile,
  modelProfileCanBeSaved,
  modelProfileIsUsable,
  modelProfileStatusLabel,
} from './model-connection-profiles.store';

/**
 * Stores the profile value used by the Model connection profiles workflow.
 */
const profile = {
  id: 'profile-local',
  name: 'Local',
  model_service_address: 'http://localhost:1234/v1',
  model_name: 'local-model',
  request_mode: 'chat',
  context_limit: 32768,
  api_key: null,
  temperature_defaults: { drafting: 0.8, editing: 0.45, analysis: 0.2 },
  decomposition_enabled: false,
  broad_rewrite_strategy: 'full_document_markdown' as const,
  supports_json_response_format: true,
  structured_output_reliability: 'unknown',
  long_form_suitability: 'unknown',
  capability_notes: [],
  compatibility_status: 'passed',
  created_at: '2026-05-17T00:00:00Z',
  updated_at: '2026-05-17T00:00:00Z',
  last_tested_at: '2026-05-17T00:00:00Z',
};

/**
 * Covers the behavior where the app validates required model profile fields.
 */
it('validates required model profile fields', () => {
  expect(modelProfileCanBeSaved(createDefaultModelProfileDraft())).toBe(false);
  expect(
    modelProfileCanBeSaved({
      ...createDefaultModelProfileDraft(),
      name: 'Local',
      model_service_address: 'http://localhost:1234/v1',
      model_name: 'local-model',
    }),
  ).toBe(true);
  expect(modelProfileStatusLabel(profile)).toBe('passed');
});

/**
 * Covers the behavior where the app treats passed and warning profiles as usable for AI commands.
 */
it('treats passed and warning profiles as usable for AI commands', () => {
  expect(modelProfileIsUsable(profile)).toBe(true);
  expect(modelProfileIsUsable({ ...profile, compatibility_status: 'warning' })).toBe(true);
  expect(modelProfileIsUsable({ ...profile, compatibility_status: 'untested' })).toBe(false);
  expect(modelProfileIsUsable({ ...profile, compatibility_status: 'failed' })).toBe(false);
  expect(
    hasUsableModelProfile(
      [{ ...profile, id: 'profile-warning', compatibility_status: 'warning' }],
      'profile-warning',
    ),
  ).toBe(true);
  expect(
    hasUsableModelProfile(
      [{ ...profile, id: 'profile-warning', compatibility_status: 'warning' }],
      'missing-profile',
    ),
  ).toBe(false);
});

/**
 * Covers the behavior where the app saves model profiles from the settings view.
 */
it('saves model profiles from the settings view', () => {
  const onSave = vi.fn();
  const onDelete = vi.fn();
  const onTest = vi.fn();

  render(
    <ModelConnectionProfilesView
      profiles={[profile]}
      status="Profile saved"
      onSave={onSave}
      onDelete={onDelete}
      onTest={onTest}
    />,
  );

  expect(screen.getByText('Model profiles')).toBeInTheDocument();
  expect(screen.getByText('Local')).toBeInTheDocument();
  expect(screen.getByText('Profile saved')).toBeInTheDocument();
  expect(screen.queryByLabelText('Profile name')).not.toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Add profile' }));
  expect(screen.getByRole('dialog', { name: 'New model profile' })).toBeInTheDocument();
  fireEvent.change(screen.getByLabelText('Profile name'), { target: { value: 'Hosted' } });
  fireEvent.change(screen.getByLabelText('Endpoint URL'), {
    target: { value: 'https://api.example.test/v1' },
  });
  fireEvent.change(screen.getByLabelText('Model name'), { target: { value: 'hosted-model' } });
  fireEvent.change(screen.getByLabelText('Drafting temperature'), { target: { value: '0.7' } });
  expect(screen.getByRole('button', { name: 'About decomposed large tasks' })).toHaveAttribute(
    'title',
    expect.stringContaining('Routes large model tasks through smaller traceable phases'),
  );
  expect(screen.getByRole('button', { name: 'About JSON response format' })).toHaveAttribute(
    'title',
    expect.stringContaining('response_format=json_object'),
  );
  fireEvent.click(screen.getByLabelText('Use JSON response format'));
  fireEvent.click(screen.getByLabelText('Enable decomposed large tasks'));
  fireEvent.click(screen.getByRole('button', { name: 'Save profile' }));

  expect(onSave).toHaveBeenCalledWith(
    expect.objectContaining({
      name: 'Hosted',
      model_service_address: 'https://api.example.test/v1',
      model_name: 'hosted-model',
      temperature_defaults: expect.objectContaining({ drafting: 0.7 }),
      decomposition_enabled: true,
      supports_json_response_format: false,
    }),
  );

  fireEvent.click(screen.getByRole('button', { name: 'Test Local' }));
  expect(onTest).toHaveBeenCalledWith(profile.id);

  fireEvent.click(screen.getByRole('button', { name: 'Delete Local' }));
  expect(screen.getByRole('dialog', { name: 'Delete model profile?' })).toHaveTextContent(
    'Delete model profile "Local"? This cannot be undone.',
  );
  expect(onDelete).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Delete profile' }));
  expect(onDelete).toHaveBeenCalledWith(profile.id);

  fireEvent.click(screen.getByRole('button', { name: 'Edit Local' }));
  expect(screen.getByRole('dialog', { name: 'Edit model profile' })).toBeInTheDocument();
  expect(screen.getByLabelText('Profile name')).toHaveValue('Local');
  expect(screen.getByLabelText('Endpoint URL')).toHaveValue('http://localhost:1234/v1');
  expect(screen.getByLabelText('Use JSON response format')).toBeChecked();
  expect(screen.getByLabelText('Enable decomposed large tasks')).not.toBeChecked();
});

/**
 * Covers the behavior where the app does not delete a model profile when confirmation is cancelled.
 */
it('does not delete a model profile when confirmation is cancelled', () => {
  const onDelete = vi.fn();

  render(
    <ModelConnectionProfilesView
      profiles={[profile]}
      onSave={vi.fn()}
      onDelete={onDelete}
      onTest={vi.fn()}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Delete Local' }));
  expect(screen.getByRole('dialog', { name: 'Delete model profile?' })).toHaveTextContent(
    'Delete model profile "Local"? This cannot be undone.',
  );
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));

  expect(onDelete).not.toHaveBeenCalled();
  expect(screen.queryByRole('dialog', { name: 'Delete model profile?' })).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app clears transient profile feedback when the settings view is left.
 */
it('clears transient profile feedback when the settings view is left', () => {
  const onClearFeedback = vi.fn();
  const { unmount } = render(
    <ModelConnectionProfilesView
      profiles={[profile]}
      status="Connected to 1 model."
      testResult={{
        profile_id: profile.id,
        status: 'passed',
        message: 'Connected to 1 model.',
        tested_at: '2026-05-17T00:00:00Z',
        model_count: 1,
        warnings: [],
      }}
      onSave={vi.fn()}
      onDelete={vi.fn()}
      onTest={vi.fn()}
      onClearFeedback={onClearFeedback}
    />,
  );

  expect(screen.getAllByText('Connected to 1 model.')).toHaveLength(1);

  unmount();

  expect(onClearFeedback).toHaveBeenCalledTimes(1);
});

/**
 * Covers the behavior where the app refreshes profiles when the settings profile view opens.
 */
it('refreshes profiles when the settings profile view opens', () => {
  const onRefresh = vi.fn();
  render(
    <ModelConnectionProfilesView
      profiles={[]}
      onSave={vi.fn()}
      onDelete={vi.fn()}
      onTest={vi.fn()}
      onRefresh={onRefresh}
    />,
  );

  expect(onRefresh).toHaveBeenCalledTimes(1);
});

/**
 * Covers the behavior where the app shows one profile feedback state at a time.
 */
it('shows one profile feedback state at a time', () => {
  const { container } = render(
    <ModelConnectionProfilesView
      profiles={[profile]}
      status="Checking model capabilities..."
      testResult={{
        profile_id: profile.id,
        status: 'passed',
        message: 'Connected to 1 model.',
        tested_at: '2026-05-17T00:00:00Z',
        model_count: 1,
        warnings: [],
      }}
      onSave={vi.fn()}
      onDelete={vi.fn()}
      onTest={vi.fn()}
    />,
  );

  expect(screen.getByText('Checking model capabilities...')).toBeInTheDocument();
  expect(screen.queryByText('Connected to 1 model.')).not.toBeInTheDocument();
  expect(
    container.querySelectorAll(
      '.model-profile-status, .model-profile-test-result, .world-entry-error',
    ),
  ).toHaveLength(1);
});

/**
 * Covers the behavior where the app shows the test result after transient profile feedback clears.
 */
it('shows the test result after transient profile feedback clears', () => {
  render(
    <ModelConnectionProfilesView
      profiles={[profile]}
      testResult={{
        profile_id: profile.id,
        status: 'passed',
        message: 'Connected to 1 model.',
        tested_at: '2026-05-17T00:00:00Z',
        model_count: 1,
        warnings: [],
      }}
      onSave={vi.fn()}
      onDelete={vi.fn()}
      onTest={vi.fn()}
    />,
  );

  expect(screen.getByText('Connected to 1 model.')).toBeInTheDocument();
});

/**
 * Covers the behavior where the app shows capability warning reasons on the profile card.
 */
it('shows capability warning reasons on the profile card', () => {
  render(
    <ModelConnectionProfilesView
      profiles={[
        {
          ...profile,
          compatibility_status: 'warning',
          structured_output_reliability: 'medium',
          long_form_suitability: 'good',
          capability_warnings: ['Recovered capability JSON from extra model text.'],
        },
      ]}
      onSave={vi.fn()}
      onDelete={vi.fn()}
      onTest={vi.fn()}
    />,
  );

  expect(screen.getByText('warning')).toBeInTheDocument();
  expect(screen.getByText('1 capability warning')).toBeInTheDocument();
  expect(screen.getByText('Recovered capability JSON from extra model text.')).toBeInTheDocument();
});

/** An existing secret must stay write-only through edit, host change and session replacement. */
it('requires a fresh API key choice for a changed endpoint and never redisplays a key', () => {
  const onSave = vi.fn();
  // Even a response from the older bridge must never populate the password input.
  const existing = {
    ...profile,
    has_credential: true,
    credential_storage: 'native' as const,
    api_key: 'secret-marker',
  };
  render(
    <ModelConnectionProfilesView
      profiles={[existing]}
      onSave={onSave}
      onDelete={vi.fn()}
      onTest={vi.fn()}
    />,
  );
  expect(screen.getByText(/API key saved securely on this device/i)).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Edit Local' }));
  expect(screen.queryByDisplayValue('secret-marker')).not.toBeInTheDocument();
  for (const name of ['Keep saved API key', 'Enter a new API key', 'Remove saved API key']) {
    expect(screen.getByRole('option', { name })).toBeInTheDocument();
  }
  fireEvent.change(screen.getByLabelText('Endpoint URL'), {
    target: { value: 'https://other.test/v1' },
  });
  const save = screen.getByRole('button', { name: 'Save profile' });
  expect(save).toBeDisabled();
  fireEvent.change(screen.getByRole('combobox', { name: 'API key' }), { target: { value: 'replace' } });
  expect(save).toBeDisabled();
  fireEvent.change(screen.getByLabelText('New API key'), { target: { value: 'fresh-secret' } });
  fireEvent.click(screen.getByLabelText('Use for this session only'));
  fireEvent.click(save);
  expect(onSave).toHaveBeenCalledWith(
    expect.objectContaining({
      credentialAction: 'replace',
      sessionOnly: true,
      api_key: 'fresh-secret',
    }),
  );
});

/** Prevent credential migration failures from masquerading as successful persistence. */
it('explains a pending migration and offers a session-only fallback', () => {
  const onSave = vi.fn();
  render(
    <ModelConnectionProfilesView
      profiles={[
        {
          ...profile,
          has_credential: true,
          credential_storage: 'migration_pending',
          capability_notes: ['1 readable reply from 2 trials'],
        },
      ]}
      onSave={onSave}
      onDelete={vi.fn()}
      onTest={vi.fn()}
    />,
  );
  expect(screen.getByText(/API key migration incomplete/i)).toBeInTheDocument();
  expect(screen.getByText('1 readable reply from 2 trials')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Edit Local' }));
  expect(screen.queryByRole('option', { name: 'Remove saved API key' })).not.toBeInTheDocument();
  fireEvent.change(screen.getByRole('combobox', { name: 'API key' }), { target: { value: 'replace' } });
  expect(screen.getByLabelText('Use for this session only')).toBeChecked();
  fireEvent.change(screen.getByLabelText('New API key'), { target: { value: 'session-replacement' } });
  fireEvent.click(screen.getByRole('button', { name: 'Use API key for this session' }));
  expect(onSave).toHaveBeenCalledWith(
    expect.objectContaining({ credentialAction: 'replace', sessionOnly: true }),
  );
});
