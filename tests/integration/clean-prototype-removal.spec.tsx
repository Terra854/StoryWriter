/**
 * Covers the Clean prototype removal workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import fixture from '../fixtures/clean-prototype-removal.json';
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
 * Covers the behavior where the app shows real empty states while preserving workspace surfaces.
 */
it('shows real empty states while preserving workspace surfaces', async () => {
  renderApp(
    <StoryWriterWorkspace
      project={fixture.project}
      workspace={fixture.workspace}
      activeDocument={null}
      documentContent=""
    />,
  );

  expect(screen.getAllByText('Clean Project').length).toBeGreaterThan(0);
  expect(screen.getByText('No stories yet')).toBeInTheDocument();
  expect(screen.getAllByText('No document open').length).toBeGreaterThan(0);
  expect(screen.getByRole('button', { name: 'Stories' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Search' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Continuity' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Revisions' })).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Search' }));
  await waitFor(() =>
    expect(screen.getByRole('textbox', { name: 'Search project' })).toBeVisible(),
  );

  const visibleText = document.body.textContent || '';
  for (const token of fixture.sampleTokens) {
    expect(visibleText).not.toContain(token);
  }
});
