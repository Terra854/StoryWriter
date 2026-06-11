/**
 * Covers the Confirm destructive actions workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ModelConnectionProfilesView } from '../../src/features/ai/model-connection-profiles';

/**
 * Covers the behavior where the app requires confirmation before deleting a model profile.
 */
it('requires confirmation before deleting a model profile', () => {
  const onDelete = vi.fn();

  render(
    <ModelConnectionProfilesView
      profiles={[
        {
          id: 'profile-local',
          name: 'Local profile',
          model_service_address: 'http://localhost:8001',
          model_name: 'local-model',
          request_mode: 'openai_compatible',
          context_limit: 8192,
          temperature_defaults: {
            drafting: 0.7,
            editing: 0.35,
            analysis: 0.2,
          },
          decomposition_enabled: false,
          supports_json_response_format: true,
          structured_output_reliability: 'good',
          long_form_suitability: 'good',
          capability_notes: [],
          capability_warnings: [],
          compatibility_status: 'passed',
          created_at: '2026-01-01T00:00:00Z',
          updated_at: '2026-01-01T00:00:00Z',
        },
      ]}
      onSave={vi.fn()}
      onDelete={onDelete}
      onTest={vi.fn()}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Delete Local profile' }));

  expect(screen.getByRole('dialog', { name: 'Delete model profile?' })).toHaveTextContent(
    'Delete model profile "Local profile"? This cannot be undone.',
  );
  expect(onDelete).not.toHaveBeenCalled();

  fireEvent.click(screen.getByRole('button', { name: 'Delete profile' }));
  expect(onDelete).toHaveBeenCalledWith('profile-local');
});
