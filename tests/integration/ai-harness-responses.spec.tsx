/**
 * Covers the Ai harness responses workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Ai harness responses workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Harness Project',
  root_path: '/tmp/harness-project',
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
 * Covers the behavior where the app shows AI harness instruction, structure, and recovery status in AI settings.
 */
it('shows AI harness instruction, structure, and recovery status in AI settings', () => {
  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Harness Project', path: '/tmp/harness-project' }}
      workspace={workspace}
      activeDocument={null}
      documentTitle=""
      documentContent=""
      modelProfiles={[]}
      activeModelProfileId={null}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Settings (Ctrl+,)' }));
  fireEvent.click(screen.getByRole('button', { name: 'AI' }));

  expect(screen.getByText('Instruction packs')).toBeInTheDocument();
  expect(screen.getByText('Structured responses')).toBeInTheDocument();
  expect(screen.getByText('Response recovery')).toBeInTheDocument();
});
