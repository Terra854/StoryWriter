/**
 * Covers the Working menu bar workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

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
 * Renders or coordinates mock Compact Context Layout for the Working menu bar UI flow.
 */
function mockCompactContextLayout(matches: boolean | (() => boolean)) {
  const originalMatchMedia = window.matchMedia;
  Object.defineProperty(window, 'matchMedia', {
    configurable: true,
    writable: true,
    value: vi.fn().mockImplementation((query: string) => ({
      matches:
        query === '(max-width: 1180px)'
          ? typeof matches === 'function'
            ? matches()
            : matches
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

  return () => {
    Object.defineProperty(window, 'matchMedia', {
      configurable: true,
      writable: true,
      value: originalMatchMedia,
    });
  };
}

/**
 * Stores the workspace value used by the Working menu bar workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Integrated Project',
  root_path: '/tmp/integrated-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Integrated Project',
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
};

/**
 * Covers the behavior where the app executes available menu actions and exposes reasons for unavailable actions.
 */
it('executes available menu actions and exposes reasons for unavailable actions', () => {
  const onSaveDocument = vi.fn();

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Integrated Project', path: '/tmp/integrated-project' }}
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
      documentDirty
      onSaveDocument={onSaveDocument}
    />,
  );

  fireEvent.click(screen.getByText('File'));
  fireEvent.click(screen.getByText('Save'));
  expect(onSaveDocument).toHaveBeenCalledTimes(1);

  fireEvent.click(screen.getByText('File'));
  const revertChapter = screen.getByText('Revert chapter').closest('.mbar-item');
  expect(revertChapter).toHaveAttribute('aria-disabled', 'true');
  expect(revertChapter).toHaveAttribute('title', 'Document snapshots are not implemented yet.');
  expect(screen.queryByText('The Sun Shard Chronicles')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app toggles and reopens the side panel from activity bar buttons.
 */
it('toggles and reopens the side panel from activity bar buttons', () => {
  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Integrated Project', path: '/tmp/integrated-project' }}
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

  expect(container.querySelector('.sidebar')).not.toBeNull();
  expect(container.querySelector('.context')).not.toBeNull();

  fireEvent.click(screen.getByTitle('Stories'));
  expect(container.querySelector('.sidebar')).toBeNull();
  expect(container.querySelector('.body')).toHaveClass('no-sidebar');
  expect(container.querySelector('.context')).not.toBeNull();

  fireEvent.click(screen.getByTitle('Stories'));
  expect(container.querySelector('.sidebar')).not.toBeNull();
  expect(container.querySelector('.body')).not.toHaveClass('no-sidebar');
  expect(container.querySelector('.context')).not.toBeNull();
  expect(container.querySelector('.body')).not.toHaveClass('no-context');

  fireEvent.click(screen.getByTitle('Stories'));
  fireEvent.click(screen.getByTitle('Search'));
  expect(container.querySelector('.mode-aside')).not.toBeNull();
  expect(container.querySelector('.body')).not.toHaveClass('no-sidebar');
  expect(container.querySelector('.context')).not.toBeNull();
  expect(container.querySelector('.body')).not.toHaveClass('no-context');
  expect(screen.getByRole('textbox', { name: 'Search project' })).toBeInTheDocument();

  expect(screen.queryByTitle('Context')).toBeNull();
  const contextToggle = container.querySelector(
    '.titlebar .actions [aria-label="Toggle context panel"]',
  );
  expect(contextToggle).not.toBeNull();

  fireEvent.click(contextToggle!);
  expect(container.querySelector('.context')).toBeNull();
  expect(container.querySelector('.body')).toHaveClass('no-context');

  fireEvent.click(contextToggle!);
  expect(container.querySelector('.context')).not.toBeNull();
  expect(screen.getByText('Story Position')).toBeInTheDocument();
  expect(screen.getByText('Linked Mentions')).toBeInTheDocument();
  expect(screen.getByText('AI Context Packet')).toBeInTheDocument();

  fireEvent.click(screen.getByTitle('Stories'));
  expect(container.querySelector('.sidebar')).not.toBeNull();
  expect(container.querySelector('.context')).not.toBeNull();
  expect(container.querySelector('.body')).not.toHaveClass('no-context');

  fireEvent.click(contextToggle!);
  expect(container.querySelector('.context')).toBeNull();
  expect(container.querySelector('.body')).toHaveClass('no-context');
});

/**
 * Covers the behavior where the app uses one side panel at a time on compact layouts.
 */
it('uses one side panel at a time on compact layouts', () => {
  const restoreMatchMedia = mockCompactContextLayout(true);
  try {
    const { container } = renderApp(
      <StoryWriterWorkspace
        project={{ id: 'project-1', name: 'Integrated Project', path: '/tmp/integrated-project' }}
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

    const contextToggle = container.querySelector(
      '.titlebar .actions [aria-label="Toggle context panel"]',
    );
    expect(contextToggle).not.toBeNull();

    fireEvent.click(contextToggle!);
    expect(container.querySelector('.sidebar')).toBeNull();
    expect(container.querySelector('.context')).not.toBeNull();
    expect(container.querySelector('.body')).toHaveClass('context-mode');

    fireEvent.click(screen.getByTitle('Stories'));
    expect(container.querySelector('.sidebar')).not.toBeNull();
    expect(container.querySelector('.context')).toBeNull();
    expect(container.querySelector('.body')).toHaveClass('no-context');
  } finally {
    restoreMatchMedia();
  }
});

/**
 * Covers the behavior where the app hides one side panel when resizing into compact layout.
 */
it('hides one side panel when resizing into compact layout', () => {
  let compact = false;
  const restoreMatchMedia = mockCompactContextLayout(() => compact);
  try {
    const { container } = renderApp(
      <StoryWriterWorkspace
        project={{ id: 'project-1', name: 'Integrated Project', path: '/tmp/integrated-project' }}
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

    expect(container.querySelector('.sidebar')).not.toBeNull();
    expect(container.querySelector('.context')).not.toBeNull();

    compact = true;
    fireEvent(window, new window.Event('resize'));

    expect(container.querySelector('.sidebar')).not.toBeNull();
    expect(container.querySelector('.context')).toBeNull();
    expect(container.querySelector('.body')).toHaveClass('no-context');
  } finally {
    restoreMatchMedia();
  }
});

/**
 * Covers the behavior where the app keeps revealed context and hides the left panel when resizing compact.
 */
it('keeps revealed context and hides the left panel when resizing compact', () => {
  let compact = false;
  const restoreMatchMedia = mockCompactContextLayout(() => compact);
  try {
    const { container } = renderApp(
      <StoryWriterWorkspace
        project={{ id: 'project-1', name: 'Integrated Project', path: '/tmp/integrated-project' }}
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

    const contextToggle = container.querySelector(
      '.titlebar .actions [aria-label="Toggle context panel"]',
    );
    expect(contextToggle).not.toBeNull();

    fireEvent.click(contextToggle!);
    expect(container.querySelector('.context')).toBeNull();

    fireEvent.click(contextToggle!);
    expect(container.querySelector('.sidebar')).not.toBeNull();
    expect(container.querySelector('.context')).not.toBeNull();
    expect(container.querySelector('.body')).toHaveClass('context-mode');

    compact = true;
    fireEvent(window, new window.Event('resize'));

    expect(container.querySelector('.sidebar')).toBeNull();
    expect(container.querySelector('.context')).not.toBeNull();
    expect(container.querySelector('.body')).toHaveClass('context-mode');
  } finally {
    restoreMatchMedia();
  }
});
