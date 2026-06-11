/**
 * Covers the Close project safely workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

vi.mock('../../src/shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({
    value,
    onChange,
    ariaLabel,
  }: {
    value: string;
    onChange: (value: string) => void;
    ariaLabel: string;
  }) => (
    <textarea
      aria-label={ariaLabel}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

/**
 * Stores the workspace value used by the Close project safely workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Close Project',
  root_path: '/tmp/close-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Close Project',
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
      content_path: '',
      metadata_path: '',
      display_order: 0,
      word_count: 2,
      scene_count: 0,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
};

/**
 * Covers the behavior where the app delegates Close project to the safe-close owner when there are dirty documents.
 */
it('delegates Close project to the safe-close owner when there are dirty documents', () => {
  const onCloseProject = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Close Project', path: '/tmp/close-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Changed text',
        word_count: 2,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent="Changed text"
      documentDirty
      dirtyDocumentCount={1}
      onCloseProject={onCloseProject}
    />,
  );

  fireEvent.click(screen.getByText('File'));
  fireEvent.click(screen.getByText('Close project'));

  expect(onCloseProject).toHaveBeenCalledTimes(1);
});
