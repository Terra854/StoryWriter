/**
 * Covers the Calendar configuration workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { renderApp } from './renderApp';
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { DEFAULT_CALENDAR_CONFIGURATION } from '../../src/features/world/calendar-configuration.store';

import { CalendarConfigurationPanel } from '../../src/features/world/calendar-configuration.panel';

/**
 * Covers the behavior where the app shows the project calendar preview in integration surfaces.
 */
it('shows the project calendar preview in integration surfaces', () => {
  renderApp(
    <CalendarConfigurationPanel
      calendar={{
        era_name: 'Ash Reckoning',
        year_prefix: 'AR',
        year_suffix: 'After Ringfall',
        present_year: 1247,
        days_per_year: 400,
        month_names: ['Ember'],
        display_format: 'year',
      }}
    />,
  );

  expect(screen.getByText(/Ash Reckoning/)).toBeInTheDocument();
  expect(screen.getByText(/AR 1247 After Ringfall/)).toBeInTheDocument();
});

/** A background refresh is not consent to overwrite a changed calendar. */
it('retains the reviewed calendar and draft on refresh and failed save', async () => {
  const save = vi.fn().mockRejectedValue(new Error('Calendar changed outside this form'));
  const project = { id: 'book', name: 'Book', path: '/selected' };
  const view = (version: string) => (
    <StoryWriterWorkspace
      project={project}
      workspace={{
        project_id: project.id,
        project_name: project.name,
        root_path: project.path,
        resolved_root: '/physical',
        stories: [],
        documents: [],
        world_entries: [],
        world_categories: [],
        active_story_id: null,
        active_document_id: null,
        calendar_version: version,
        calendar: { ...DEFAULT_CALENDAR_CONFIGURATION, era_name: version },
      }}
      onSaveProjectCalendar={save}
    />
  );
  const { rerender } = renderApp(view('before'));
  fireEvent.click(screen.getByText('Story'));
  fireEvent.click(screen.getByText('Calendar settings…'));
  fireEvent.change(screen.getByDisplayValue('before'), { target: { value: 'Author draft' } });
  rerender(view('after'));
  fireEvent.click(screen.getByRole('button', { name: 'Save calendar' }));
  expect(await screen.findByText(/Calendar changed outside this form/)).toBeInTheDocument();
  expect(screen.getByDisplayValue('Author draft')).toBeInTheDocument();
  expect(save).toHaveBeenCalledWith(expect.objectContaining({ era_name: 'Author draft' }), {
    expected_project_id: 'book',
    expected_root: '/physical',
    expected_disk_version: 'before',
  });
});
