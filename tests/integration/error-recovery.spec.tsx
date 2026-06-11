/**
 * Covers the Error recovery workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';

import { ProjectSearchPanel } from '../../src/features/search/project-search';
import {
  loadProjectSearchFilters,
  searchProject,
} from '../../src/features/search/project-search.api';

vi.mock('../../src/features/search/project-search.api', () => ({
  emptyProjectSearchFilters: () => ({
    contentTypes: [],
    storyIds: [],
    categoryIds: [],
    statuses: [],
  }),
  loadProjectSearchFilters: vi.fn(),
  searchProject: vi.fn(),
}));

beforeEach(() => {
  vi.mocked(loadProjectSearchFilters).mockResolvedValue({
    contentTypes: [],
    stories: [],
    categories: [],
    statuses: [],
  });
  vi.mocked(searchProject).mockRejectedValue(new Error('Index file is locked.'));
});

/**
 * Covers the behavior where the app shows recovery guidance when project search fails.
 */
it('shows recovery guidance when project search fails', async () => {
  render(
    <ProjectSearchPanel projectPath="/tmp/project" loadedDocuments={[]} onOpenResult={vi.fn()} />,
  );

  fireEvent.change(screen.getByLabelText('Search project'), {
    target: { value: 'bridge' },
  });

  await waitFor(() => {
    expect(screen.getByText(/Index file is locked./)).toBeInTheDocument();
    expect(
      screen.getByText(/Try a shorter query or reopen the project if the folder moved./),
    ).toBeInTheDocument();
  });
});
