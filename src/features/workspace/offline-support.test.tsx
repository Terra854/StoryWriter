/** Exercise real Home menus and privacy boundaries without desktop services or a network. */
import { fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { version } from '../../../package.json';
import { StartFromHomeView } from '../home/start-from-home';
import { buildCommandPaletteItems } from './command-palette.store';

/** Sensitive fixture strings must remain local, even with stale shortcuts on screen. */
const recent = {
  project_id: 'private-id',
  name: 'Unpublished manuscript',
  root_path: '/home/secret-user/private-project',
  last_opened_at: '2026-04-01T12:00:00Z',
  last_active_story_id: null,
  last_active_document_id: null,
  last_workspace_mode: 'files',
  missing: false,
  word_count: 7709,
  story_count: 3,
  active_branch: 'sensitive-branch',
};

/** Leave the desktop bridge absent so viewing support must work in a browser preview too. */
const home = {
  recentProjects: [recent],
  onOpenProject: vi.fn(),
  onOpenRecentProject: vi.fn(),
  onNewStory: vi.fn(),
};

afterEach(() => {
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

/** Keyboard activation unmounts the submenu. Focus must return to the permanent root. */
function chooseHelp(label: string) {
  const help = screen.getByRole('menuitem', { name: 'Help' });
  help.focus();
  fireEvent.keyDown(help, { key: 'Enter' });
  const command = screen.getByRole('menuitem', { name: label });
  expect(command).toHaveAttribute('aria-disabled', 'false');
  command.focus();
  fireEvent.keyDown(command, { key: 'Enter' });
  return help;
}

it('opens offline guidance and versioned release details with keyboard focus restoration', () => {
  render(<StartFromHomeView {...home} />);
  const open = screen.getByRole('button', { name: 'Open help' });
  open.focus();
  fireEvent.click(open);
  expect(screen.getByRole('dialog', { name: 'Getting started' })).toBeInTheDocument();
  fireEvent.keyDown(screen.getByRole('button', { name: 'Close guide' }), { key: 'Escape' });
  expect(open).toHaveFocus();
  for (const page of ['About StoryWriter', 'Release notes']) {
    const help = chooseHelp(page);
    const dialog = screen.getByRole('dialog', { name: page });
    expect(dialog).toHaveTextContent(version);
    expect(dialog).toHaveTextContent('preview');
    expect(within(dialog).getByRole('button', { name: 'Close guide' })).toHaveFocus();
    fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
    expect(help).toHaveFocus();
  }
});

it('copies only the reviewed summary on request and leaves a manual fallback on denial', async () => {
  const writeText = vi.fn().mockResolvedValueOnce(undefined).mockRejectedValueOnce(Error('secret'));
  const fetch = vi.fn();
  vi.stubGlobal('fetch', fetch);
  vi.stubGlobal('navigator', { clipboard: { writeText }, userAgent: 'private-machine-name' });
  render(<StartFromHomeView {...home} modelProfileError="https://private-model.test/sk-secret" />);
  chooseHelp('Report an issue…');
  const dialog = screen.getByRole('dialog', { name: 'Report an issue' });
  const summary = within(dialog).getByRole('textbox', { name: 'Support summary' });
  expect(summary).toHaveAttribute('readonly');
  expect(summary).toHaveValue(
    `StoryWriter ${version} (preview)\nDesktop bridge: not detected\nProject format: 1.0.0`,
  );
  expect(writeText).not.toHaveBeenCalled();
  const copy = within(dialog).getByRole('button', { name: 'Copy support summary' });
  fireEvent.click(copy);
  expect(await screen.findByText('Support summary copied.')).toBeInTheDocument();
  expect(writeText).toHaveBeenCalledWith((summary as globalThis.HTMLTextAreaElement).value);
  fireEvent.click(copy);
  expect(await screen.findByText(/copy the selected text manually/i)).toBeInTheDocument();
  expect(summary).toHaveFocus();
  expect(dialog.textContent).not.toMatch(/private|secret|unpublished manuscript|7709/i);
  expect(fetch).not.toHaveBeenCalled();
});

it('reports bridge presence without inspecting project files or calling the bridge', () => {
  const invoke = vi.fn();
  vi.stubGlobal('__TAURI_INTERNALS__', { invoke, metadata: { label: 'secret-project' } });
  render(<StartFromHomeView {...home} />);
  const open = screen.getByRole('button', { name: 'Open help' });
  open.focus();
  fireEvent.click(open);
  fireEvent.click(screen.getByRole('button', { name: 'Report an issue' }));
  expect(screen.getByRole('textbox', { name: 'Support summary' })).toHaveValue(
    `StoryWriter ${version} (preview)\nDesktop bridge: detected\nProject format: 1.0.0`,
  );
  expect(invoke).not.toHaveBeenCalled();
  fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
  expect(open).toHaveFocus();
});

it('distinguishes an unreadable recent list from empty and leaves known projects usable', () => {
  const retry = vi.fn();
  const failure = { ...home, recentProjectsError: true, onRetryRecentProjects: retry };
  const view = render(<StartFromHomeView {...failure} recentProjects={[]} />);
  expect(screen.getByRole('alert')).toHaveTextContent('Could not load recent projects.');
  fireEvent.click(screen.getByRole('menuitem', { name: 'File' }));
  fireEvent.mouseEnter(screen.getByText('Open recent'));
  expect(screen.getByText('Recent list unavailable')).toBeInTheDocument();
  expect(screen.queryByText('No recent projects')).not.toBeInTheDocument();
  fireEvent.keyDown(screen.getByText('Open recent'), { key: 'Escape' });
  fireEvent.click(screen.getByRole('button', { name: 'Retry recent projects' }));
  expect(retry).toHaveBeenCalledOnce();
  view.rerender(<StartFromHomeView {...failure} />);
  fireEvent.click(screen.getByRole('button', { name: 'Open' }));
  expect(home.onOpenRecentProject).toHaveBeenCalledWith(recent.root_path);
  view.rerender(<StartFromHomeView {...home} recentProjects={[]} />);
  expect(screen.getByText('No recent projects')).toBeInTheDocument();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});

it.each([true, false])('makes Help commands searchable with projectOpen=%s', (projectOpen) => {
  const items = buildCommandPaletteItems({
    projectOpen,
    activeDocument: false,
    aiConfigured: false,
    unsavedChanges: false,
    recentProjectCount: 0,
    alternateDocumentCount: 0,
  });
  for (const action of ['help:about', 'help:release', 'help:issue']) {
    expect(items.find((item) => item.action === action)?.enabled).toBe(true);
  }
});
