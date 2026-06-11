/**
 * Covers the Edit manuscript text workflow at the React integration layer. These tests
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
 * Stores the workspace value used by the Edit manuscript text workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Writing Project',
  root_path: '/tmp/writing-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Writing Project',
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
 * Covers the behavior where the app edits manuscript text in the accepted workspace surface and saves through the menu.
 */
it('edits manuscript text in the accepted workspace surface and saves through the menu', () => {
  const onDocumentTitleChange = vi.fn();
  const onDocumentChange = vi.fn();
  const onSaveDocument = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Writing Project', path: '/tmp/writing-project' }}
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
      documentDirty
      onDocumentTitleChange={onDocumentTitleChange}
      onDocumentChange={onDocumentChange}
      onSaveDocument={onSaveDocument}
    />,
  );

  fireEvent.change(screen.getByLabelText('Document title'), {
    target: { value: 'Chapter One' },
  });
  fireEvent.change(screen.getByLabelText('Manuscript editor'), {
    target: { value: 'Original text with a real edit.' },
  });
  fireEvent.click(screen.getByText('File'));
  fireEvent.click(screen.getByText('Save'));

  expect(onDocumentTitleChange).toHaveBeenCalledWith('Chapter One');
  expect(onDocumentChange).toHaveBeenCalledWith('Original text with a real edit.');
  expect(onSaveDocument).toHaveBeenCalledTimes(1);
  expect(screen.queryByText('Hands That Listen')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app uses the latest save callback when saving from the keyboard.
 */
it('uses the latest save callback when saving from the keyboard', () => {
  const firstSave = vi.fn();
  const latestSave = vi.fn();

  const { rerender } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Writing Project', path: '/tmp/writing-project' }}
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
      documentDirty
      onSaveDocument={firstSave}
    />,
  );

  rerender(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Writing Project', path: '/tmp/writing-project' }}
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
      documentTitle="Chapter One"
      documentContent="Original text with a real edit."
      documentDirty
      onSaveDocument={latestSave}
    />,
  );

  expect(screen.getAllByText('Chapter One').length).toBeGreaterThan(1);

  fireEvent.keyDown(window, { key: 's', ctrlKey: true });

  expect(firstSave).not.toHaveBeenCalled();
  expect(latestSave).toHaveBeenCalledTimes(1);
});
