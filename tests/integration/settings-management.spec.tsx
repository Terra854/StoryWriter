/**
 * Covers the Settings management workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { StoryWriterHome } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Covers the behavior where the app persists app settings from the settings modal without requiring a project.
 */
it('persists app settings from the settings modal without requiring a project', () => {
  renderApp(
    <StoryWriterHome
      recentProjects={[]}
      onOpenProject={() => undefined}
      onOpenRecentProject={() => undefined}
      onNewStory={() => undefined}
    />,
  );

  fireEvent.click(screen.getByTitle('Settings'));
  fireEvent.click(screen.getByRole('button', { name: 'Appearance' }));
  fireEvent.click(screen.getByRole('button', { name: 'Compact' }));
  fireEvent.click(screen.getByRole('button', { name: 'Editor' }));
  fireEvent.change(screen.getByPlaceholderText('Search settings…'), {
    target: { value: 'font size' },
  });

  expect(JSON.parse(localStorage.getItem('storywriter.settings.values') ?? '{}')).toMatchObject({
    'appearance.density': 'compact',
  });
  expect(document.documentElement.style.getPropertyValue('--tab-h')).toBe('30px');
  expect(screen.getByText('Font size')).toBeInTheDocument();
});
