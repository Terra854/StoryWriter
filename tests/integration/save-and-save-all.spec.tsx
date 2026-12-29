/**
 * Covers the Save and save all workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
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
 * Stores the workspace value used by the Save and save all workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Save Project',
  root_path: '/tmp/save-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Save Project',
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
 * Covers the behavior where the app runs save-all from the File menu for dirty open documents.
 */
it('runs save-all from the File menu for dirty open documents', async () => {
  const onSaveAllDocuments = vi.fn().mockResolvedValue(true);

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Save Project', path: '/tmp/save-project' }}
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
      onSaveAllDocuments={onSaveAllDocuments}
    />,
  );

  fireEvent.click(screen.getByText('File'));
  fireEvent.click(screen.getByText('Save all'));

  await waitFor(() => {
    expect(onSaveAllDocuments).toHaveBeenCalledTimes(1);
  });
});

it('consumes save shortcuts while a close decision is pending, even with focus on Cancel', () => {
  const onSaveDocument = vi.fn().mockResolvedValue(true);
  const onSaveAllDocuments = vi.fn().mockResolvedValue(true);
  renderApp(
    <>
      <StoryWriterWorkspace
        project={{ id: 'project-1', name: 'Save Project', path: '/tmp/save-project' }}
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
        closePending
        onSaveDocument={onSaveDocument}
        onSaveAllDocuments={onSaveAllDocuments}
      />
      <button>Cancel</button>
    </>,
  );
  const cancel = screen.getByText('Cancel');
  cancel.focus();
  for (const shiftKey of [false, true]) {
    expect(fireEvent.keyDown(cancel, { key: 's', code: 'KeyS', ctrlKey: true, shiftKey })).toBe(
      false,
    );
  }
  expect(onSaveDocument).not.toHaveBeenCalled();
  expect(onSaveAllDocuments).not.toHaveBeenCalled();
});
