/**
 * Covers the Project tree navigation workflow at the React integration layer. These tests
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
 * Stores the workspace value used by the Project tree navigation workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Tree Project',
  root_path: '/tmp/tree-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Main Story',
      kind: 'novel',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
      display_order: 0,
    },
    {
      id: 'story-side',
      project_id: 'project-1',
      name: 'Side Story',
      kind: 'novella',
      status: 'outline',
      logline: '',
      timeline_anchor: null,
      display_order: 1,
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
    {
      id: 'chapter-side',
      story_id: 'story-side',
      title: 'Side Opening',
      kind: 'chapter',
      status: 'outline',
      content_path: '',
      metadata_path: '',
      display_order: 0,
      word_count: 0,
      scene_count: 0,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
};

/**
 * Covers the behavior where the app shows real stories and opens chapters from the project tree.
 */
it('shows real stories and opens chapters from the project tree', () => {
  const onOpenDocument = vi.fn();

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Tree Project', path: '/tmp/tree-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 2,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent=""
      onOpenDocument={onOpenDocument}
    />,
  );

  expect(screen.getAllByText('Main Story').length).toBeGreaterThan(0);
  expect(screen.getByText('Side Story')).toBeInTheDocument();

  const sideOpening = Array.from(container.querySelectorAll('.tree .tree-row')).find((row) =>
    row.textContent?.includes('Side Opening'),
  ) as HTMLElement;
  fireEvent.click(sideOpening);

  expect(onOpenDocument).toHaveBeenCalledWith('story-side', 'chapter-side');
});
