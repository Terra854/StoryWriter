/**
 * Tests Empty states behavior for the workspace feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Empty States.
 */
import { expect, it } from 'vitest';

import { workspaceEmptyState, workspaceEmptyStatesForContext } from './empty-states.store';

/**
 * Covers the behavior where the app describes actionable empty states for a brand-new project.
 */
it('describes actionable empty states for a brand-new project', () => {
  expect(
    workspaceEmptyStatesForContext({
      storyCount: 0,
      documentCount: 0,
      worldCategoryCount: 0,
      worldEntryCount: 0,
      revisionCount: 0,
      modelProfileCount: 0,
      activeDocument: false,
    }).map((state) => state.surface),
  ).toEqual(['stories', 'worldCategories', 'search', 'revisions', 'context', 'assistant']);

  expect(workspaceEmptyState('stories')).toMatchObject({
    title: 'No stories yet',
    actionLabel: 'New story',
  });
});
