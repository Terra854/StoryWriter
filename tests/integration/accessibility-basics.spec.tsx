/**
 * Covers the Accessibility basics workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import fixture from '../fixtures/accessibility-basics.json';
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

vi.mock('../../src/features/search/project-search.api', () => ({
  emptyProjectSearchFilters: () => ({
    contentTypes: [],
    storyIds: [],
    categoryIds: [],
    statuses: [],
  }),
  loadProjectSearchFilters: vi.fn().mockResolvedValue({
    contentTypes: [],
    stories: [],
    categories: [],
    statuses: [],
  }),
  searchProject: vi.fn().mockResolvedValue({
    query: '',
    resultCount: 0,
    results: [],
    filters: {
      contentTypes: [],
      storyIds: [],
      categoryIds: [],
      statuses: [],
    },
  }),
}));

/**
 * Stores the workspace value used by the Accessibility basics workflow.
 */
const workspace = {
  project_id: fixture.project.id,
  project_name: fixture.project.name,
  root_path: fixture.project.path,
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: fixture.project.id,
      name: fixture.project.name,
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
      word_count: 4,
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
 * Covers the behavior where the app supports core workspace workflows through keyboard-visible accessible controls.
 */
it('supports core workspace workflows through keyboard-visible accessible controls', async () => {
  const onSaveDocument = vi.fn();
  const onCreateStory = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={fixture.project}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: fixture.activeDocumentContent,
        word_count: 4,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentContent={fixture.activeDocumentContent}
      documentDirty
      onSaveDocument={onSaveDocument}
      onCreateStory={onCreateStory}
    />,
  );

  expect(screen.getByLabelText('Manuscript editor')).toBeVisible();

  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  expect(screen.getByRole('dialog', { name: 'Command palette' })).toBeVisible();
  const commandSearch = screen.getByRole('combobox', { name: 'Search commands' });
  fireEvent.change(commandSearch, { target: { value: 'save document' } });
  fireEvent.keyDown(commandSearch, { key: 'Enter' });
  expect(onSaveDocument).toHaveBeenCalledTimes(1);

  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  fireEvent.change(screen.getByRole('combobox', { name: 'Search commands' }), {
    target: { value: 'create story' },
  });
  fireEvent.keyDown(screen.getByRole('combobox', { name: 'Search commands' }), { key: 'Enter' });
  const newStoryDialog = screen.getByRole('dialog', { name: 'New story' });
  expect(newStoryDialog).toBeVisible();
  fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Keyboard Story' } });
  fireEvent.click(screen.getByRole('button', { name: /create story/i }));
  expect(onCreateStory).toHaveBeenCalledWith(expect.objectContaining({ name: 'Keyboard Story' }));

  fireEvent.click(screen.getByRole('button', { name: 'Search' }));
  await waitFor(() =>
    expect(screen.getByRole('textbox', { name: 'Search project' })).toBeVisible(),
  );

  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  fireEvent.change(screen.getByRole('combobox', { name: 'Search commands' }), {
    target: { value: 'open settings' },
  });
  fireEvent.keyDown(screen.getByRole('combobox', { name: 'Search commands' }), { key: 'Enter' });
  expect(screen.getByRole('dialog', { name: 'Settings' })).toBeVisible();
  expect(screen.getByRole('textbox', { name: 'Search settings' })).toBeVisible();
});
