/**
 * Tests Project title and breadcrumbs behavior for the workspace feature. The cases describe
 * the expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Project Title And Breadcrumbs.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { ProjectTitleBreadcrumbsView } from './project-title-and-breadcrumbs';

/**
 * Covers the behavior where the app renders project, story, and document names in the title area.
 */
it('renders project, story, and document names in the title area', () => {
  render(
    <ProjectTitleBreadcrumbsView
      breadcrumbs={{
        appName: 'StoryWriter',
        projectName: 'Real Project',
        storyName: 'Real Project',
        documentTitle: 'Chapter 1',
      }}
    />,
  );

  expect(screen.getByLabelText('Project breadcrumbs')).toHaveTextContent(
    'StoryWriter-Real Project/Real Project/Chapter 1',
  );
});
