/**
 * Covers the Word and scene counts workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Word and scene counts workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Metrics Project',
  root_path: '/tmp/metrics-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Metrics Project',
      kind: 'novel',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
      display_order: 0,
    },
  ],
  documents: [
    {
      id: 'chapter-1',
      story_id: 'story-main',
      title: 'Metrics Chapter',
      kind: 'chapter',
      status: 'draft',
      content_path: '',
      metadata_path: '',
      display_order: 0,
      word_count: 8,
      scene_count: 2,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
  world_categories: [],
  world_entries: [],
};

/**
 * Covers the behavior where the app shows manuscript word and scene counts for the active document.
 */
it('shows manuscript word and scene counts for the active document', () => {
  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Metrics Project', path: '/tmp/metrics-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Metrics Chapter',
        content: '# Opening\nTwo words here.\n\n## Second scene\nLyra waits.',
        word_count: 8,
        scene_count: 2,
        last_saved_at: null,
      }}
      documentTitle="Metrics Chapter"
      documentContent="# Opening\nTwo words here.\n\n## Second scene\nLyra waits."
    />,
  );

  expect(screen.getByText('8 words · 2 scenes')).toBeInTheDocument();
});
