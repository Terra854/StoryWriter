/**
 * Tests Edit story metadata behavior for the editor feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Edit Story Metadata.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { EditStoryMetadataView } from './edit-story-metadata';

/**
 * Stores the story value used by the Edit story metadata workflow.
 */
const story = {
  id: 'story-main',
  project_id: 'project',
  name: 'Original',
  kind: 'novel',
  status: 'draft',
  logline: 'Old logline.',
  timeline_anchor: 'exact:1200',
  display_order: 1,
};

/**
 * Covers the behavior where the app collects updated story metadata before saving.
 */
it('collects updated story metadata before saving', () => {
  const onSave = vi.fn();

  render(<EditStoryMetadataView story={story} onSave={onSave} />);

  fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Renamed Arc' } });
  fireEvent.change(screen.getByLabelText('Kind'), { target: { value: 'novella' } });
  fireEvent.change(screen.getByLabelText('Status'), { target: { value: 'canon' } });
  fireEvent.change(screen.getByLabelText('Timeline hint'), { target: { value: 'after flood' } });
  fireEvent.change(screen.getByLabelText('Logline'), { target: { value: 'New premise.' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save story' }));

  expect(onSave).toHaveBeenCalledWith({
    storyId: 'story-main',
    name: 'Renamed Arc',
    kind: 'novella',
    status: 'canon',
    logline: 'New premise.',
    timelineAnchor: 'after flood',
  });
});
