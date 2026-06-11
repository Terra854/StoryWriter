/**
 * Covers the Focus mode workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Focus mode workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Focus Project',
  root_path: '/tmp/focus-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Focus Story',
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
      title: 'Chapter 1',
      kind: 'chapter',
      status: 'draft',
      content_path: 'stories/story-main/manuscript/chapter-1.md',
      metadata_path: 'stories/story-main/manuscript/chapter-1.json',
      display_order: 0,
      word_count: 2,
      scene_count: 1,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
  world_categories: [],
  world_entries: [],
};

/**
 * Covers the behavior where the app hides nonessential panels while the manuscript remains editable.
 */
it('hides nonessential panels while the manuscript remains editable', () => {
  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Focus Project', path: '/tmp/focus-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Focused words',
        word_count: 2,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentContent="Focused words"
      activeDocumentTabId="story-main:chapter-1"
    />,
  );

  expect(screen.getByText('Local project · 1 document')).toBeInTheDocument();
  expect(screen.getByLabelText('Context panel')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Enter focus mode' }));

  expect(screen.queryByText('Local project · 1 document')).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Context panel')).not.toBeInTheDocument();
  expect(screen.getByLabelText('Document title')).toHaveValue('Chapter 1');

  fireEvent.click(screen.getByRole('button', { name: 'Exit focus mode' }));

  expect(screen.getByText('Local project · 1 document')).toBeInTheDocument();
  expect(screen.getByLabelText('Context panel')).toBeInTheDocument();
});
