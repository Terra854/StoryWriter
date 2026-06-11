/**
 * Covers the Project title and breadcrumbs workflow at the React integration layer. These
 * tests document the expected user flow and component collaboration.
 */
import { screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { ProjectTitleBreadcrumbsView } from '../../src/features/workspace/project-title-and-breadcrumbs';
import { renderApp } from './renderApp';

/**
 * Covers the behavior where the app keeps breadcrumb display as a real workspace component.
 */
it('keeps breadcrumb display as a real workspace component', () => {
  renderApp(
    <ProjectTitleBreadcrumbsView
      breadcrumbs={{
        appName: 'StoryWriter',
        projectName: 'Integrated Project',
        storyName: 'Integrated Project',
        documentTitle: 'Chapter 1',
      }}
    />,
  );

  expect(screen.getByLabelText('Project breadcrumbs')).toHaveTextContent('Integrated Project');
  expect(screen.queryByText('The Sun Shard Chronicles')).not.toBeInTheDocument();
});
