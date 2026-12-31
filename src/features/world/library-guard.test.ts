/** Exercise the desktop boundary without opening a real project or invoking Tauri. */
import { describe, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { updateCalendarConfiguration } from './calendar-configuration.api';
import { DEFAULT_CALENDAR_CONFIGURATION } from './calendar-configuration.store';
import { createWorldCategory, saveWorldCategories } from './create-world-categories.api';
import { createWorldEntry } from './create-world-entries.api';
import { deleteWorldEntry } from './delete-world-entries.api';
import { requireLibraryReview, reviewedLibrary } from './library-guard';

vi.mock('../../shared/api/tauriClient', () => ({
  invokeCommand: vi.fn().mockResolvedValue({ workspace: {} }),
}));

const owner = { project_id: 'book', resolved_root: '/physical/book' };

describe('reviewed library operations', () => {
  it('keeps the originally reviewed bytes across a workspace refresh', () => {
    const source = { ...owner, calendar_version: 'old' };
    const review = reviewedLibrary(source, source.calendar_version);
    source.calendar_version = 'refreshed';
    expect(requireLibraryReview(owner.project_id, source, review)).toEqual({
      expected_project_id: 'book',
      expected_root: '/physical/book',
      expected_disk_version: 'old',
    });
  });

  it('fails closed for missing versions, replaced projects and copies with the same UUID', () => {
    const review = reviewedLibrary(owner, 'before');
    expect(reviewedLibrary(owner)).toBeNull();
    expect(reviewedLibrary({ ...owner, resolved_root: '' }, 'before')).toBeNull();
    expect(() => requireLibraryReview('book', owner, null)).toThrow(/review/);
    expect(() => requireLibraryReview('different', owner, review)).toThrow(/review/);
    expect(() =>
      requireLibraryReview('book', { ...owner, resolved_root: '/copy' }, review),
    ).toThrow(/review/);
    expect(() => requireLibraryReview('book', { ...owner, project_id: 'new' }, review)).toThrow(
      /review/,
    );
  });

  it('sends the original guard separately from editable fields for every desktop mutation', async () => {
    const path = '/selected/book';
    const guard = requireLibraryReview('book', owner, reviewedLibrary(owner, 'version'));
    await updateCalendarConfiguration(path, DEFAULT_CALENDAR_CONFIGURATION, guard);
    await createWorldCategory(path, { name: 'Place', iconKey: 'map', accentColor: 'blue' }, guard);
    await saveWorldCategories(path, [], guard);
    await createWorldEntry(
      path,
      { name: 'Pier', categoryId: 'places', status: 'draft', summary: '' },
      guard,
    );
    await deleteWorldEntry(path, 'pier', guard);
    expect(vi.mocked(invokeCommand).mock.calls).toEqual(
      [
        'update_calendar_configuration',
        'create_world_category',
        'save_world_categories',
        'create_world_entry',
        'delete_world_entry',
      ].map((name) => [name, { guard, request: expect.objectContaining({ project_path: path }) }]),
    );
  });
});
