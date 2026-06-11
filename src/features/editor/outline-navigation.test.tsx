/**
 * Tests Outline navigation behavior for the editor feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Outline Navigation.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { OutlineNavigationView } from './outline-navigation';
import {
  buildOutlineNavigationModel,
  parseOutlineNavigationItems,
} from './outline-navigation.store';

/**
 * Covers the behavior where the app builds outline entries from headings, scene breaks, and plain scene markers.
 */
it('builds outline entries from headings, scene breaks, and plain scene markers', () => {
  const items = parseOutlineNavigationItems(
    '# **Opening**\n\nProse\n\n---\n\n```md\n# Hidden\n```\n\n## Scene Two\nScene 3: Aftermath',
  );

  expect(items.map((item) => [item.kind, item.level, item.title, item.line])).toEqual([
    ['heading', 1, 'Opening', 1],
    ['scene', 2, 'Scene break 1', 5],
    ['heading', 2, 'Scene Two', 11],
    ['scene', 2, 'Scene 3 Aftermath', 12],
  ]);
  expect(items.find((item) => item.title === 'Hidden')).toBeUndefined();
});

/**
 * Covers the behavior where the app renders a clickable outline for the active manuscript.
 */
it('renders a clickable outline for the active manuscript', () => {
  const onJump = vi.fn();
  const model = buildOutlineNavigationModel({
    documentKey: 'story-main:chapter-1',
    documentTitle: 'Chapter 1',
    content: '# Opening\n\n## Second Scene',
  });

  render(<OutlineNavigationView model={model} onJump={onJump} />);
  fireEvent.click(screen.getByRole('button', { name: /Second Scene/i }));

  expect(screen.getByLabelText('Manuscript outline')).toHaveTextContent('Chapter 1');
  expect(onJump).toHaveBeenCalledWith(expect.objectContaining({ title: 'Second Scene' }));
});

/**
 * Covers the behavior where the app shows a manuscript-specific empty state when outline navigation is disabled.
 */
it('shows a manuscript-specific empty state when outline navigation is disabled', () => {
  render(
    <OutlineNavigationView
      model={buildOutlineNavigationModel({
        content: '# World Entry',
        enabled: false,
        documentTitle: 'World entry',
      })}
      onJump={() => undefined}
    />,
  );

  expect(screen.getByText('No manuscript open')).toBeInTheDocument();
});
