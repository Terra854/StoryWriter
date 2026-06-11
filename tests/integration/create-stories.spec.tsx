/**
 * Covers the Create stories workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Create stories workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Story Project',
  root_path: '/tmp/story-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Story Project',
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
      word_count: 0,
      scene_count: 0,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
};

/**
 * Covers the behavior where the app opens the real create-story workflow from the workspace menu.
 */
it('opens the real create-story workflow from the workspace menu', async () => {
  const onCreateStory = vi.fn().mockResolvedValue(undefined);

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Story Project', path: '/tmp/story-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentContent=""
      onCreateStory={onCreateStory}
    />,
  );

  fireEvent.click(screen.getByText('File'));
  fireEvent.click(screen.getAllByText('New story…')[0]);
  fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Second Arc' } });
  fireEvent.change(screen.getByLabelText('Kind'), { target: { value: 'Novella' } });
  fireEvent.click(screen.getByRole('button', { name: /create story/i }));

  await waitFor(() => {
    expect(onCreateStory).toHaveBeenCalledWith(
      expect.objectContaining({
        name: 'Second Arc',
        kind: 'Novella',
        status: 'outline',
      }),
    );
  });
  expect(screen.queryByText('The Ash Kingdoms')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app scopes duplicate chapter ids to their stories in the project tree and tabs.
 */
it('scopes duplicate chapter ids to their stories in the project tree and tabs', () => {
  const onOpenDocument = vi.fn();
  const twoStoryWorkspace = {
    ...workspace,
    active_story_id: 'story-two',
    active_document_id: 'chapter-1',
    stories: [
      workspace.stories[0],
      {
        id: 'story-two',
        project_id: 'project-1',
        name: 'Second Arc',
        kind: 'novella',
        status: 'draft',
        logline: '',
        timeline_anchor: null,
        display_order: 1,
      },
    ],
    documents: [
      workspace.documents[0],
      {
        ...workspace.documents[0],
        story_id: 'story-two',
        content_path: 'stories/story-two/manuscript/chapter-1.md',
        metadata_path: 'stories/story-two/manuscript/chapter-1.json',
      },
    ],
  };

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Story Project', path: '/tmp/story-project' }}
      workspace={twoStoryWorkspace}
      activeDocument={{
        story_id: 'story-two',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent=""
      documentDirty
      onOpenDocument={onOpenDocument}
    />,
  );

  expect(container.querySelectorAll('.tree .tree-row.active')).toHaveLength(1);
  expect(container.querySelectorAll('.tree .modified-dot')).toHaveLength(1);
  expect(container.querySelectorAll('.tabs .tab.active')).toHaveLength(1);
  expect(container.querySelectorAll('.story-folder .tree-row')).toHaveLength(2);

  fireEvent.click(container.querySelectorAll('.story-head')[1]);
  expect(container.querySelectorAll('.story-folder .tree-row')).toHaveLength(1);

  fireEvent.keyDown(container.querySelectorAll('.story-head')[1], { key: 'Enter' });
  expect(container.querySelectorAll('.story-folder .tree-row')).toHaveLength(2);

  fireEvent.click(container.querySelector('.tree-section-head') as HTMLElement);
  expect(container.querySelectorAll('.story-folder .tree-row')).toHaveLength(0);

  fireEvent.click(container.querySelector('.tree-section-head') as HTMLElement);
  expect(container.querySelectorAll('.story-folder .tree-row')).toHaveLength(2);

  fireEvent.click(container.querySelectorAll('.tree .tree-row')[0]);
  expect(onOpenDocument).toHaveBeenLastCalledWith('story-main', 'chapter-1');

  fireEvent.click(container.querySelectorAll('.tabs .tab')[0]);
  expect(onOpenDocument).toHaveBeenLastCalledWith('story-main', 'chapter-1');
});

/**
 * Covers the behavior where the app confirms before deleting a story from the project tree.
 */
it('confirms before deleting a story from the project tree', () => {
  const onDeleteStory = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Story Project', path: '/tmp/story-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentContent=""
      onDeleteStory={onDeleteStory}
    />,
  );

  fireEvent.click(screen.getByLabelText('Delete Story Project'));

  expect(screen.getByRole('dialog', { name: 'Delete story?' })).toHaveTextContent(
    'Delete "Story Project" and all of its chapters? This cannot be undone.',
  );
  expect(onDeleteStory).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Delete story' }));
  expect(onDeleteStory).toHaveBeenCalledWith('story-main');
});

/**
 * Covers the behavior where the app confirms before deleting a manuscript document from the project tree.
 */
it('confirms before deleting a manuscript document from the project tree', () => {
  const onDeleteDocument = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Story Project', path: '/tmp/story-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentContent=""
      onDeleteDocument={onDeleteDocument}
    />,
  );

  fireEvent.click(screen.getByLabelText('Delete Chapter 1'));

  expect(screen.getByRole('dialog', { name: 'Delete document?' })).toHaveTextContent(
    'Delete "Chapter 1"? This cannot be undone.',
  );
  expect(onDeleteDocument).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Delete document' }));
  expect(onDeleteDocument).toHaveBeenCalledWith('story-main', 'chapter-1');
});

/**
 * Covers the behavior where the app does not delete a manuscript document when confirmation is cancelled.
 */
it('does not delete a manuscript document when confirmation is cancelled', () => {
  const onDeleteDocument = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Story Project', path: '/tmp/story-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 0,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentContent=""
      documentDirty
      onDeleteDocument={onDeleteDocument}
    />,
  );

  fireEvent.click(screen.getByLabelText('Delete Chapter 1'));

  expect(screen.getByRole('dialog', { name: 'Delete document?' })).toHaveTextContent(
    'Delete "Chapter 1" and discard its unsaved changes? This cannot be undone.',
  );
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(onDeleteDocument).not.toHaveBeenCalled();
  expect(screen.queryByRole('dialog', { name: 'Delete document?' })).not.toBeInTheDocument();
});
