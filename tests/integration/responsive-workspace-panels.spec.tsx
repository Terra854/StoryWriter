/**
 * Covers the Responsive workspace panels workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';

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

/**
 * Stores the original Match Media value used by the Responsive workspace panels workflow.
 */
const originalMatchMedia = window.matchMedia;

afterEach(() => {
  Object.defineProperty(window, 'matchMedia', {
    configurable: true,
    writable: true,
    value: originalMatchMedia,
  });
});

/**
 * Renders or coordinates mock Viewport Width for the Responsive workspace panels UI flow.
 */
function mockViewportWidth(width: number) {
  Object.defineProperty(window, 'matchMedia', {
    configurable: true,
    writable: true,
    value: vi.fn().mockImplementation((query: string) => ({
      matches: query.includes('920px')
        ? width <= 920
        : query.includes('1180px')
          ? width <= 1180
          : false,
      media: query,
      onchange: null,
      addListener: vi.fn(),
      removeListener: vi.fn(),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      dispatchEvent: vi.fn(),
    })),
  });
}

/**
 * Stores the workspace value used by the Responsive workspace panels workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Responsive Project',
  root_path: '/tmp/responsive-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Responsive Story',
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
      content_path: 'stories/story-main/manuscript/chapter-1.md',
      metadata_path: 'stories/story-main/manuscript/chapter-1.json',
      display_order: 0,
      word_count: 3,
      scene_count: 1,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      last_saved_at: null,
    },
  ],
  world_categories: [],
  world_entries: [],
};

/**
 * Renders or coordinates render Responsive Workspace for the Responsive workspace panels UI
 * flow.
 */
function renderResponsiveWorkspace() {
  return renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Responsive Project', path: '/tmp/responsive-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'one two three',
        word_count: 3,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentContent="one two three"
    />,
  );
}

/**
 * Covers the behavior where the app keeps one workspace panel visible at a time on compact screens.
 */
it('keeps one workspace panel visible at a time on compact screens', async () => {
  mockViewportWidth(820);
  const { container } = renderResponsiveWorkspace();

  await waitFor(() => {
    expect(container.querySelector('.body')).toHaveClass('responsive-compact');
    expect(container.querySelector('.sidebar')).not.toBeNull();
    expect(container.querySelector('.context')).toBeNull();
  });

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));

  await waitFor(() => {
    expect(container.querySelector('.sidebar')).toBeNull();
    expect(screen.getByLabelText('Context panel')).toBeInTheDocument();
    expect(container.querySelector('.body')).toHaveClass('context-mode');
  });

  fireEvent.click(screen.getByTitle('Stories'));

  await waitFor(() => {
    expect(container.querySelector('.sidebar')).not.toBeNull();
    expect(container.querySelector('.context')).toBeNull();
    expect(container.querySelector('.body')).toHaveClass('no-context');
  });
});

/**
 * Covers the behavior where the app resets compact panels to the left workspace panel.
 */
it('resets compact panels to the left workspace panel', async () => {
  mockViewportWidth(820);
  const { container } = renderResponsiveWorkspace();

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  await waitFor(() => expect(container.querySelector('.sidebar')).toBeNull());

  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  fireEvent.change(screen.getByPlaceholderText(/type a command/i), {
    target: { value: 'workspace panels' },
  });
  fireEvent.click(screen.getByText('Reset Workspace Panels'));

  await waitFor(() => {
    expect(container.querySelector('.sidebar')).not.toBeNull();
    expect(container.querySelector('.context')).toBeNull();
  });
});
