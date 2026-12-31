/**
 * Covers the Timeline events workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { renderApp } from './renderApp';
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { TimelineEventsView } from '../../src/features/world/timeline-events';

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
 * Covers the behavior where the app shows timeline events in chronological order.
 */
it('shows timeline events in chronological order', () => {
  renderApp(
    <TimelineEventsView
      calendar={{
        era_name: 'Common Era',
        year_prefix: 'YR',
        year_suffix: '',
        present_year: 20,
        days_per_year: 365,
        month_names: [],
        display_format: 'year',
      }}
      events={[
        {
          id: 'event_later',
          project_id: 'project-1',
          title: 'Later',
          description: '',
          date_mode: 'exact',
          year: 20,
          tags: [],
          created_at: '',
          updated_at: '',
        },
        {
          id: 'event_earlier',
          project_id: 'project-1',
          title: 'Earlier',
          description: '',
          date_mode: 'exact',
          year: 10,
          tags: [],
          created_at: '',
          updated_at: '',
        },
      ]}
    />,
  );

  expect(screen.getAllByRole('listitem').map((item) => item.textContent)).toEqual([
    'Earlier · YR 10',
    'Later · YR 20',
  ]);
});

/** Re-rendering simulates a new timeline snapshot while an edit or review stays open. */
function workspace(handlers: Record<string, unknown>, year = 10) {
  return (
    <StoryWriterWorkspace
      {...handlers}
      project={{ id: 'project-1', name: 'Timeline Project', path: '/tmp/timeline-project' }}
      workspace={{
        project_id: 'project-1',
        project_name: 'Timeline Project',
        root_path: '/tmp/timeline-project',
        active_story_id: 'story-main',
        active_document_id: 'chapter-1',
        calendar: {
          era_name: 'Common Era',
          year_prefix: 'YR',
          year_suffix: '',
          present_year: 20,
          days_per_year: 365,
          month_names: [],
          display_format: 'year',
        },
        timeline_events: [
          {
            id: 'event-founding',
            project_id: 'project-1',
            title: 'Founding',
            description: 'The city is founded.',
            date_mode: 'exact',
            year,
            tags: [],
            created_at: '',
            updated_at: '',
          },
        ],
        stories: [
          {
            id: 'story-main',
            project_id: 'project-1',
            name: 'Anchored Story',
            kind: 'novel',
            status: 'draft',
            logline: '',
            timeline_anchor: 'exact:12',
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
            content_path: '',
            metadata_path: '',
            display_order: 0,
            word_count: 2,
            scene_count: 0,
            created_at: '',
            updated_at: '',
            last_saved_at: null,
          },
        ],
      }}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: '',
        word_count: 2,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent=""
    />
  );
}

it('renders real timeline lanes and saves the authored order of an exact event', async () => {
  const update = vi.fn().mockResolvedValue(undefined);
  renderApp(workspace({ onUpdateTimelineEvent: update }));
  fireEvent.click(screen.getByRole('button', { name: 'Timeline' }));

  expect(screen.getByText('World timeline')).toBeInTheDocument();
  expect(
    screen.getByRole('button', {
      name: 'Founding, YR 10. Click to view this year, double-click to edit.',
    }),
  ).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Anchored Story, YR 12' })).toBeInTheDocument();
  expect(screen.queryByText(/^characters$/i)).not.toBeInTheDocument();
  expect(screen.queryByText('Alive characters')).not.toBeInTheDocument();
  expect(screen.getByText('World-state lanes')).toBeInTheDocument();
  // An empty project explains how to populate the live knowledge inspector.
  expect(screen.getByText('Add a world entry to inspect saved facts.')).toBeInTheDocument();
  fireEvent.doubleClick(screen.getByRole('button', { name: /Founding, YR 10/ }));
  const order = screen.getByLabelText('Order within year');
  fireEvent.change(order, { target: { value: '0' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save event' }));
  expect(update).toHaveBeenCalledWith(
    expect.objectContaining({ id: 'event-founding', year: 10, time_order: 0 }),
    expect.objectContaining({ id: 'event-founding', year: 10, title: 'Founding' }),
  );
  await screen.findByRole('button', { name: 'Create event' });
});

it('retains the exact reader snapshot and provides refresh without discarding a stale draft', async () => {
  const update = vi.fn().mockRejectedValue(new Error('save_conflict: event changed'));
  const refresh = vi.fn().mockResolvedValue(undefined);
  const handlers = { onUpdateTimelineEvent: update, onRefreshTimelineEvents: refresh };
  const view = renderApp(workspace(handlers));
  fireEvent.click(screen.getByRole('button', { name: 'Timeline' }));
  fireEvent.doubleClick(screen.getByRole('button', { name: /Founding, YR 10/ }));
  fireEvent.change(screen.getByLabelText('Edit event'), { target: { value: 'Draft' } });
  view.rerender(workspace(handlers, 850));
  fireEvent.click(screen.getByRole('button', { name: 'Save event' }));
  expect(update).toHaveBeenCalledWith(
    expect.objectContaining({ title: 'Draft', year: 10 }),
    expect.objectContaining({ title: 'Founding', year: 10 }),
  );
  fireEvent.click(await screen.findByRole('button', { name: 'Refresh timeline' }));
  await screen.findByText(/Your draft is unchanged/);
  expect(refresh).toHaveBeenCalledOnce();
  expect(screen.getByLabelText('Edit event')).toHaveValue('Draft');
  expect(screen.getByLabelText('Year')).toHaveValue(10);
});

it('shows affected links, supports cancel and blocks unrepairable removal until re-reviewed', async () => {
  const preview = vi
    .fn()
    .mockResolvedValueOnce({
      references: ['Story anchor · Novel'],
      blockers: [],
      impact_version: 'old',
    })
    .mockResolvedValueOnce({
      references: [],
      blockers: ['Reassign Sequel first'],
      impact_version: 'blocked',
    })
    .mockResolvedValueOnce({ references: [], blockers: [], impact_version: 'current' });
  const remove = vi.fn().mockResolvedValue(undefined);
  renderApp(workspace({ onPreviewTimelineEventRemoval: preview, onDeleteTimelineEvent: remove }));
  fireEvent.click(screen.getByRole('button', { name: 'Timeline' }));
  const review = () => fireEvent.click(screen.getByRole('button', { name: 'Delete Founding' }));
  review();
  await screen.findByText('Story anchor · Novel');
  expect(remove).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  review();
  await screen.findByText('Reassign Sequel first');
  expect(screen.queryByRole('button', { name: 'Confirm deletion' })).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  review();
  fireEvent.click(await screen.findByRole('button', { name: 'Confirm deletion' }));
  expect(remove).toHaveBeenCalledExactlyOnceWith(
    expect.objectContaining({ id: 'event-founding', year: 10 }),
    'current',
  );
  await screen.findByRole('button', { name: 'Create event' });
});
