/**
 * Covers the Model connection profiles workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Model connection profiles workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Profiles Project',
  root_path: '/tmp/profiles-project',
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
 * Covers the behavior where the app opens model profiles from AI settings and saves a profile draft.
 */
it('opens model profiles from AI settings and saves a profile draft', () => {
  const onSaveModelProfile = vi.fn();
  const onClearModelProfileFeedback = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Profiles Project', path: '/tmp/profiles-project' }}
      workspace={workspace}
      activeDocument={null}
      documentTitle=""
      documentContent=""
      modelProfiles={[]}
      activeModelProfileId={null}
      modelProfileStatus="Connected to 1 model."
      onSaveModelProfile={onSaveModelProfile}
      onClearModelProfileFeedback={onClearModelProfileFeedback}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Settings (Ctrl+,)' }));
  fireEvent.click(screen.getByRole('button', { name: 'AI' }));

  expect(screen.getByText('Model profiles')).toBeInTheDocument();
  expect(screen.queryByText('ai.provider')).not.toBeInTheDocument();
  expect(screen.queryByText('ai.endpoint')).not.toBeInTheDocument();
  expect(screen.queryByText('ai.model')).not.toBeInTheDocument();
  expect(screen.queryByText('ai.apiKey')).not.toBeInTheDocument();
  expect(screen.queryByText('ai.contextBudget')).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Profile name')).not.toBeInTheDocument();
  expect(screen.getByText('Connected to 1 model.')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Add profile' }));
  expect(screen.getByRole('dialog', { name: 'New model profile' })).toBeInTheDocument();
  fireEvent.change(screen.getByLabelText('Profile name'), { target: { value: 'Local' } });
  fireEvent.change(screen.getByLabelText('Endpoint URL'), {
    target: { value: 'http://localhost:1234/v1' },
  });
  fireEvent.change(screen.getByLabelText('Model name'), { target: { value: 'local-model' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save profile' }));

  expect(onSaveModelProfile).toHaveBeenCalledWith(
    expect.objectContaining({
      name: 'Local',
      model_service_address: 'http://localhost:1234/v1',
      model_name: 'local-model',
    }),
  );

  fireEvent.click(screen.getByRole('button', { name: 'General' }));
  expect(onClearModelProfileFeedback).toHaveBeenCalledTimes(1);
});
