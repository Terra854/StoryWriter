/**
 * Covers the Unsaved change indicators workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

vi.mock('../../src/shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({
    value,
    onChange,
    ariaLabel,
    className,
  }: {
    value: string;
    onChange: (value: string) => void;
    ariaLabel: string;
    className?: string;
  }) => (
    <textarea
      aria-label={ariaLabel}
      className={className}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

/**
 * Stores the workspace value used by the Unsaved change indicators workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Unsaved Indicator Project',
  root_path: '/tmp/unsaved-indicator-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Unsaved Indicator Project',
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
      scene_count: 0,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
};

/**
 * Renders or coordinates render Workspace for the Unsaved change indicators UI flow.
 */
function renderWorkspace(documentDirty: boolean) {
  return (
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Unsaved Indicator Project', path: '/tmp/project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Original text',
        word_count: 2,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentContent="Original text"
      documentDirty={documentDirty}
    />
  );
}

/**
 * Covers the behavior where the app marks dirty documents in the editor chrome and clears the markers after save.
 */
it('marks dirty documents in the editor chrome and clears the markers after save', () => {
  const { rerender } = renderApp(renderWorkspace(true));

  expect(screen.getAllByText('Unsaved changes').length).toBeGreaterThan(0);
  expect(screen.getAllByTitle('Chapter 1 has unsaved changes.').length).toBeGreaterThan(0);

  rerender(renderWorkspace(false));

  expect(screen.queryByTitle('Chapter 1 has unsaved changes.')).not.toBeInTheDocument();
  expect(screen.getAllByText('Saved').length).toBeGreaterThan(0);
});
