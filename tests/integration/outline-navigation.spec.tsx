/**
 * Covers the Outline navigation workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Outline navigation workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Outline Project',
  root_path: '/tmp/outline-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Outline Project',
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
      word_count: 11,
      scene_count: 2,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
  world_categories: [],
  world_entries: [],
};

/**
 * Covers the behavior where the app shows active manuscript outline entries in the project sidebar.
 */
it('shows active manuscript outline entries in the project sidebar', () => {
  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Outline Project', path: '/tmp/outline-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '# Opening\n\nText.\n\n---\n\n## Second Scene\nMore text.',
        word_count: 11,
        scene_count: 2,
        last_saved_at: null,
      }}
      documentContent={'# Opening\n\nText.\n\n---\n\n## Second Scene\nMore text.'}
      activeDocumentTabId="story-main:chapter-1"
    />,
  );

  expect(screen.getByLabelText('Manuscript outline')).toHaveTextContent('Opening');
  expect(screen.getByLabelText('Manuscript outline')).toHaveTextContent('Scene break 1');
  expect(screen.getByRole('button', { name: /Second Scene/i })).toBeInTheDocument();
});

/**
 * Covers the behavior where the app reveals outline navigation from the command palette action.
 */
it('reveals outline navigation from the command palette action', () => {
  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Outline Project', path: '/tmp/outline-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '# Opening',
        word_count: 1,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentContent="# Opening"
      activeDocumentTabId="story-main:chapter-1"
    />,
  );

  fireEvent.click(screen.getByTitle('Command palette'));
  fireEvent.change(screen.getByPlaceholderText('Type a command…'), {
    target: { value: 'outline' },
  });

  expect(screen.getByText('Show Manuscript Outline')).toBeInTheDocument();
});
