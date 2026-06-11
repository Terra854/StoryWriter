/**
 * Tests Start from home behavior for the home feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app home and project entry frontend behavior for Start From Home.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';

import { StartFromHomeView } from './start-from-home';
import type { ModelProfile } from '../ai/model-connection-profiles.types';
import type { StartFromHomeRecentProject } from './start-from-home.types';

/**
 * Stores the recent Project value used by the Start from home workflow.
 */
const recentProject: StartFromHomeRecentProject = {
  project_id: 'fixture-project',
  name: 'Fixture Project',
  root_path: '/tmp/storywriter-fixture',
  last_opened_at: new Date().toISOString(),
  last_active_story_id: null,
  last_active_document_id: null,
  last_workspace_mode: 'files',
  missing: false,
  word_count: 1200,
  story_count: 1,
  active_branch: 'local',
};

/**
 * Stores the model Profile value used by the Start from home workflow.
 */
const modelProfile: ModelProfile = {
  id: 'profile-local',
  name: 'Local Model',
  model_service_address: 'http://localhost:1234/v1',
  model_name: 'local-model',
  request_mode: 'chat',
  context_limit: 32768,
  api_key: null,
  temperature_defaults: { drafting: 0.8, editing: 0.45, analysis: 0.2 },
  structured_output_reliability: 'unknown',
  long_form_suitability: 'unknown',
  capability_notes: [],
  capability_warnings: [],
  compatibility_status: 'passed',
  created_at: '2026-05-17T00:00:00Z',
  updated_at: '2026-05-17T00:00:00Z',
  last_tested_at: '2026-05-17T00:00:00Z',
};

beforeEach(() => {
  localStorage.clear();
  document.documentElement.removeAttribute('style');
});

/**
 * Covers the behavior where the app renders real recent projects without sample project placeholders.
 */
it('renders real recent projects without sample project placeholders', () => {
  render(
    <StartFromHomeView
      recentProjects={[recentProject]}
      onOpenProject={() => undefined}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
    />,
  );

  expect(screen.getAllByText('Fixture Project')).toHaveLength(2);
  expect(screen.getByRole('button', { name: /^open$/i })).toBeInTheDocument();
  expect(screen.getByTitle('Remove Fixture Project from Recent Projects')).toBeInTheDocument();
  expect(screen.getByText('Resume workspace')).toBeInTheDocument();
  expect(screen.getByText('1,200')).toBeInTheDocument();
  expect(screen.queryByText(/1,000 words today/i)).not.toBeInTheDocument();
  expect(screen.queryByText(/95,000 total/i)).not.toBeInTheDocument();
  expect(screen.queryByText('The Sun Shard Chronicles')).not.toBeInTheDocument();
  expect(screen.queryByText('Marisol')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app renders missing recent projects as actionable missing-folder entries.
 */
it('renders missing recent projects as actionable missing-folder entries', () => {
  render(
    <StartFromHomeView
      recentProjects={[
        { ...recentProject, project_id: 'missing-project', name: 'Vanished Draft', missing: true },
      ]}
      onOpenProject={() => undefined}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
    />,
  );

  expect(screen.getByText('Vanished Draft')).toBeInTheDocument();
  expect(screen.getByText('Missing local project')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: /locate/i })).toBeInTheDocument();
  expect(screen.getByTitle('Remove Vanished Draft from Recent Projects')).toBeInTheDocument();
});

/**
 * Covers the behavior where the app shows an actionable empty state when there are no recents.
 */
it('shows an actionable empty state when there are no recents', () => {
  render(
    <StartFromHomeView
      recentProjects={[]}
      onOpenProject={() => undefined}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
    />,
  );

  expect(screen.getByText('Create or open a project')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: /new project/i })).toBeInTheDocument();
  expect(screen.getAllByRole('button', { name: /open/i }).length).toBeGreaterThan(0);
  expect(screen.getByRole('button', { name: /clone/i })).toBeDisabled();
});

/**
 * Covers the behavior where the app opens settings from the homepage and applies appearance preferences.
 */
it('opens settings from the homepage and applies appearance preferences', () => {
  render(
    <StartFromHomeView
      recentProjects={[]}
      onOpenProject={() => undefined}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
    />,
  );

  fireEvent.click(screen.getByTitle('Settings'));
  fireEvent.click(screen.getByRole('button', { name: /appearance/i }));
  fireEvent.click(screen.getByRole('button', { name: 'Compact' }));

  expect(document.documentElement.style.getPropertyValue('--tab-h')).toBe('30px');
  expect(JSON.parse(localStorage.getItem('storywriter.settings.values') ?? '{}')).toMatchObject({
    'appearance.density': 'compact',
  });
});

/**
 * Covers the behavior where the app opens the command palette from the homepage and runs home actions.
 */
it('opens the command palette from the homepage and runs home actions', () => {
  const onOpenProject = vi.fn();

  render(
    <StartFromHomeView
      recentProjects={[]}
      onOpenProject={onOpenProject}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
    />,
  );

  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  fireEvent.change(screen.getByPlaceholderText(/type a command/i), {
    target: { value: 'open project' },
  });
  fireEvent.click(screen.getByText('Open Project'));

  expect(onOpenProject).toHaveBeenCalledTimes(1);
});

/**
 * Covers the behavior where the app opens model profile settings from the homepage command palette.
 */
it('opens model profile settings from the homepage command palette', () => {
  render(
    <StartFromHomeView
      recentProjects={[]}
      onOpenProject={() => undefined}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
      modelProfiles={[modelProfile]}
      activeModelProfileId={modelProfile.id}
      onSaveModelProfile={vi.fn()}
      onSetActiveModelProfile={vi.fn()}
      onDeleteModelProfile={vi.fn()}
      onTestModelProfile={vi.fn()}
      onRefreshModelProfiles={vi.fn()}
      onClearModelProfileFeedback={vi.fn()}
    />,
  );

  fireEvent.click(screen.getByTitle('Command palette'));
  fireEvent.change(screen.getByPlaceholderText(/type a command/i), {
    target: { value: 'model profiles' },
  });
  fireEvent.click(screen.getByText('Open Model Profiles'));

  expect(screen.getByText('Model profiles')).toBeInTheDocument();
  expect(screen.getByText('Local Model')).toBeInTheDocument();
});

/**
 * Covers the behavior where the app shows app model profile settings from the homepage before a project is loaded.
 */
it('shows app model profile settings from the homepage before a project is loaded', () => {
  const onRefreshModelProfiles = vi.fn();

  render(
    <StartFromHomeView
      recentProjects={[]}
      onOpenProject={() => undefined}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
      modelProfiles={[modelProfile]}
      activeModelProfileId={modelProfile.id}
      onSaveModelProfile={vi.fn()}
      onSetActiveModelProfile={vi.fn()}
      onDeleteModelProfile={vi.fn()}
      onTestModelProfile={vi.fn()}
      onRefreshModelProfiles={onRefreshModelProfiles}
      onClearModelProfileFeedback={vi.fn()}
    />,
  );

  fireEvent.click(screen.getByTitle('Settings'));
  fireEvent.click(screen.getByRole('button', { name: 'AI' }));

  expect(screen.getByText('Model profiles')).toBeInTheDocument();
  expect(screen.getByText('Local Model')).toBeInTheDocument();
  expect(screen.getByText('local-model · http://localhost:1234/v1')).toBeInTheDocument();
  expect(screen.getByText('passed')).toBeInTheDocument();
  expect(onRefreshModelProfiles).toHaveBeenCalledTimes(1);
});
