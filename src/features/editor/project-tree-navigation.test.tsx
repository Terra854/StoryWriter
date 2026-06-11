/**
 * Tests Project tree navigation behavior for the editor feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Project Tree Navigation.
 */
import { expect, it } from 'vitest';

import { buildProjectTreeModel } from './project-tree-navigation.store';

/**
 * Covers the behavior where the app groups real workspace documents under their stories.
 */
it('groups real workspace documents under their stories', () => {
  const tree = buildProjectTreeModel({
    activeTabId: 'story-main:chapter-2',
    dirtyTabIds: ['story-main:chapter-2'],
    workspace: {
      project_id: 'p',
      project_name: 'Project',
      root_path: '/tmp/project',
      active_story_id: 'story-main',
      active_document_id: 'chapter-2',
      stories: [
        {
          id: 'story-main',
          project_id: 'p',
          name: 'Main',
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
          title: 'One',
          kind: 'chapter',
          status: 'draft',
          content_path: '',
          metadata_path: '',
          display_order: 0,
          word_count: 0,
          scene_count: 0,
          created_at: '',
          updated_at: '',
          last_saved_at: null,
        },
        {
          id: 'chapter-2',
          story_id: 'story-main',
          title: 'Two',
          kind: 'chapter',
          status: 'draft',
          content_path: '',
          metadata_path: '',
          display_order: 1,
          word_count: 0,
          scene_count: 0,
          created_at: '',
          updated_at: '',
          last_saved_at: null,
        },
      ],
    },
  });

  expect(tree.stories[0].documents).toHaveLength(2);
  expect(tree.stories[0].documents[1]).toMatchObject({ active: true, dirty: true });
});
