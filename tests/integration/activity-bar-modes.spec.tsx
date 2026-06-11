/**
 * Covers the Activity bar modes workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, within } from '@testing-library/react';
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
 * Stores the workspace value used by the Activity bar modes workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Modes Project',
  root_path: '/tmp/modes-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Modes Project',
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
 * Covers the behavior where the app switches activity icons to real project mode panels.
 */
it('switches activity icons to real project mode panels', () => {
  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Modes Project', path: '/tmp/modes-project' }}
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
    />,
  );

  expect(screen.queryByRole('button', { name: 'AI assistant' })).not.toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  const rightPanel = screen.getByRole('complementary', { name: 'Context panel' });
  expect(within(rightPanel).getByText('Assistant')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Open Assistant' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  expect(screen.getByRole('button', { name: 'Toggle context panel' })).toHaveAttribute(
    'aria-pressed',
    'false',
  );
  expect(
    screen.queryByText('Configure a model profile before running AI workflows.'),
  ).not.toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  expect(screen.getByRole('button', { name: 'Open Assistant' })).toHaveAttribute(
    'aria-pressed',
    'false',
  );
  expect(screen.queryByRole('complementary', { name: 'Context panel' })).not.toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Toggle context panel' }));
  expect(screen.getByRole('button', { name: 'Toggle context panel' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  expect(
    within(screen.getByRole('complementary', { name: 'Context panel' })).getByText('Context'),
  ).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Search' }));
  expect(screen.getByRole('textbox', { name: 'Search project' })).toBeInTheDocument();
});
