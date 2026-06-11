/**
 * Covers the Multiple document tabs workflow at the React integration layer. These tests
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
 * Stores the workspace value used by the Multiple document tabs workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Tabbed Project',
  root_path: '/tmp/tabbed-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Tabbed Project',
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
    {
      id: 'chapter-2',
      story_id: 'story-main',
      title: 'Chapter 2',
      kind: 'chapter',
      status: 'draft',
      content_path: 'stories/story-main/manuscript/chapter-2.md',
      metadata_path: 'stories/story-main/manuscript/chapter-2.json',
      display_order: 1,
      word_count: 3,
      scene_count: 1,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
};

/**
 * Stores the open Document Tabs value used by the Multiple document tabs workflow.
 */
const openDocumentTabs = [
  {
    id: 'story-main:chapter-1',
    storyId: 'story-main',
    documentId: 'chapter-1',
    title: 'Chapter 1',
    content: 'Original text',
    savedTitle: 'Chapter 1',
    savedContent: 'Original text',
    wordCount: 2,
    sceneCount: 0,
    lastSavedAt: null,
    dirty: false,
    saving: false,
  },
  {
    id: 'story-main:chapter-2',
    storyId: 'story-main',
    documentId: 'chapter-2',
    title: 'Chapter 2',
    content: '# Scene\n\nChanged text',
    savedTitle: 'Chapter 2',
    savedContent: '# Scene',
    wordCount: 3,
    sceneCount: 1,
    lastSavedAt: null,
    dirty: true,
    saving: false,
  },
];

/**
 * Covers the behavior where the app switches and closes real document tabs from the accepted workspace chrome.
 */
it('switches and closes real document tabs from the accepted workspace chrome', () => {
  const onOpenDocument = vi.fn();
  const onCloseDocumentTab = vi.fn();

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Tabbed Project', path: '/tmp/tabbed-project' }}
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
      documentTitle="Chapter 1"
      documentContent="Original text"
      openDocumentTabs={openDocumentTabs}
      activeDocumentTabId="story-main:chapter-1"
      dirtyDocumentCount={1}
      onOpenDocument={onOpenDocument}
      onCloseDocumentTab={onCloseDocumentTab}
    />,
  );

  expect(container.querySelector('.tree-row.dirty .modified-dot')).toBeInTheDocument();

  fireEvent.click(screen.getByLabelText('Chapter 2 has unsaved changes.'));
  fireEvent.click(screen.getByText('Window'));
  fireEvent.click(screen.getByText('Close tab'));

  expect(onOpenDocument).toHaveBeenCalledWith('story-main', 'chapter-2');
  expect(onCloseDocumentTab).toHaveBeenCalledWith('story-main:chapter-1');
});

/**
 * Covers the behavior where the app does not fall back to placeholder manuscript prose after the last real tab closes.
 */
it('does not fall back to placeholder manuscript prose after the last real tab closes', () => {
  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Tabbed Project', path: '/tmp/tabbed-project' }}
      workspace={workspace}
      activeDocument={null}
      documentTitle=""
      documentContent=""
      openDocumentTabs={[]}
      activeDocumentTabId={null}
    />,
  );

  expect(container.querySelectorAll('.tabs .tab')).toHaveLength(0);
  expect(screen.getAllByText('No document open').length).toBeGreaterThan(0);
  expect(container.querySelector('.editor-toolbar')).not.toBeInTheDocument();
  expect(
    Array.from(container.querySelectorAll('.tree .filename')).some(
      (row) => row.textContent === 'No document open',
    ),
  ).toBe(false);
  expect(screen.queryByText('Hands That Listen')).not.toBeInTheDocument();
  expect(screen.queryByText(/Continue writing/)).not.toBeInTheDocument();
});
