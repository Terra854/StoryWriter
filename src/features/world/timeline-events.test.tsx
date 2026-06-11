/**
 * Tests Timeline events behavior for the world feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app worldbuilding frontend behavior for Timeline Events.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { TimelineEventsView } from './timeline-events';
import { normalizeTimelineEventDraft, sortTimelineEvents } from './timeline-events.store';

/**
 * Covers the behavior where the app sorts timeline events by year then title.
 */
it('sorts timeline events by year then title', () => {
  const sorted = sortTimelineEvents([
    { title: 'Later', year: 20 },
    { title: 'Alpha', year: 10 },
    { title: 'Beta', year: 10 },
  ]);

  expect(sorted.map((event) => event.title)).toEqual(['Alpha', 'Beta', 'Later']);
});

/**
 * Covers the behavior where the app normalizes timeline event drafts for command payloads.
 */
it('normalizes timeline event drafts for command payloads', () => {
  expect(
    normalizeTimelineEventDraft({
      title: '  Ringfall ',
      description: '  The ring breaks. ',
      date_mode: 'exact',
      year: 1247,
      tags: [' canon ', 'canon', ''],
    }),
  ).toMatchObject({
    title: 'Ringfall',
    description: 'The ring breaks.',
    tags: ['canon'],
  });
});

/**
 * Covers the behavior where the app renders timeline events with project calendar labels.
 */
it('renders timeline events with project calendar labels', () => {
  render(
    <TimelineEventsView
      calendar={{
        era_name: 'Ash Reckoning',
        year_prefix: 'AR',
        year_suffix: '',
        present_year: 1247,
        days_per_year: 365,
        month_names: [],
        display_format: 'year',
      }}
      events={[
        {
          id: 'event_ringfall',
          project_id: 'project-1',
          title: 'Ringfall',
          description: '',
          date_mode: 'exact',
          year: 1247,
          tags: [],
          created_at: '',
          updated_at: '',
        },
      ]}
    />,
  );

  expect(screen.getByText('Ringfall')).toBeInTheDocument();
  expect(screen.getByText(/AR 1247/)).toBeInTheDocument();
});
