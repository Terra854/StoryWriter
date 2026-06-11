/**
 * Covers the Model capability detection workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Model capability detection workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Capability Project',
  root_path: '/tmp/capability-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
  stories: [],
  documents: [],
  world_categories: [],
  world_entries: [],
};

/**
 * Stores the profile value used by the Model capability detection workflow.
 */
const profile = {
  id: 'profile-local',
  name: 'Local',
  model_service_address: 'http://localhost:1234/v1',
  model_name: 'local-model',
  request_mode: 'chat',
  context_limit: 65536,
  api_key: null,
  temperature_defaults: { drafting: 0.8, editing: 0.45, analysis: 0.2 },
  structured_output_reliability: 'high',
  long_form_suitability: 'good',
  capability_notes: ['Observed context limit: 65536 tokens.'],
  compatibility_status: 'passed',
  created_at: '2026-05-17T00:00:00Z',
  updated_at: '2026-05-17T00:00:00Z',
  last_tested_at: '2026-05-17T00:00:00Z',
};

/**
 * Covers the behavior where the app shows capability summary and exposes the capability test action.
 */
it('shows capability summary and exposes the capability test action', () => {
  const onTestModelProfile = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Capability Project', path: '/tmp/capability-project' }}
      workspace={workspace}
      activeDocument={null}
      documentTitle=""
      documentContent=""
      modelProfiles={[profile]}
      activeModelProfileId={profile.id}
      onTestModelProfile={onTestModelProfile}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Settings (Ctrl+,)' }));
  fireEvent.click(screen.getByRole('button', { name: 'AI' }));

  expect(screen.getByText('Context 66k · Structured high · Long-form good')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Test Local' }));
  expect(onTestModelProfile).toHaveBeenCalledWith(profile.id);
});
