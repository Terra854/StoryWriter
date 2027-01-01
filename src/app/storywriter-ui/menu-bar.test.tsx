/** Check the actual application menus against the shared command prerequisites. */
import { fireEvent, render, screen, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { MenuBar } from './menu-bar';

const ready = {
  projectOpen: true,
  activeDocument: true,
  activeManuscript: true,
  aiConfigured: true,
  unsavedChanges: false,
};

/** Trigger menus from their labels, avoiding nested menuitem text in the accessible name. */
function open(label: string) {
  fireEvent.click(screen.getByText(label, { selector: '.mbar-root-label' }));
  return within(screen.getByRole('menu', { name: label }));
}

it('routes revision history to the existing review panel and keeps unsaved prerequisites', () => {
  const onAction = vi.fn();
  const { rerender } = render(
    <MenuBar onAction={onAction} menuContext={ready} recentProjects={[]} />,
  );
  const file = open('File');
  expect(file.getByRole('menuitem', { name: /Save all/ })).toHaveAttribute('aria-disabled', 'true');
  expect(file.getByRole('menuitem', { name: /Compile manuscript/ })).toHaveAttribute(
    'aria-disabled',
    'false',
  );
  rerender(
    <MenuBar
      onAction={onAction}
      menuContext={{ ...ready, unsavedChanges: true }}
      recentProjects={[]}
    />,
  );
  expect(file.getByRole('menuitem', { name: /Save all/ })).toHaveAttribute(
    'aria-disabled',
    'false',
  );
  fireEvent.keyDown(file.getByRole('menuitem', { name: /Revision history/ }), { key: 'Enter' });
  expect(onAction).toHaveBeenCalledExactlyOnceWith('showRevisions');
  expect(screen.queryByRole('menu')).toBeNull();
});

it('keeps unavailable implementations out of menus and names the selected profile prerequisite', () => {
  const modelReason = 'Draft model · Check this profile first.';
  render(
    <MenuBar
      onAction={vi.fn()}
      menuContext={{ ...ready, aiConfigured: false, modelReason }}
      recentProjects={[]}
    />,
  );
  for (const [menu, removed] of Object.entries({
    File: /Revert chapter/,
    Edit: /Replace…/,
    View: /Split editor|Show line numbers|Typewriter/,
    Selection: /Select sentence|Select scene|Move line up/,
    Window: /Minimize|Zoom|Bring all/,
    Story: /Generate scene summary/,
  })) {
    expect(open(menu).queryByText(removed)).toBeNull();
  }
  expect(screen.getByRole('menuitem', { name: /Run continuity audit/ })).toHaveAttribute(
    'title',
    modelReason,
  );
});
