/** Shared synthetic fixture for disclosure and sidebar tests. No application data is imported. */
import type { BoardData, PlanningProps, Series } from '../types';

/** A later publication takes place earlier. Both books intentionally use the same chapter slug. */
export function fixtures(): PlanningProps {
  const series: Series = {
    id: 'books',
    title: 'PRIVATE series',
    story_ids: ['first', 'prequel'],
    disclosures: [],
  };
  const boards: Record<string, BoardData> = {};
  const stories = ['first', 'prequel', 'unrelated'];
  for (const [order, story_id] of stories.entries()) {
    const at = {
      story_id,
      chapter_id: 'same',
      scene_id: story_id + '-scene',
      label: 'PRIVATE caption',
    };
    boards[story_id] = {
      chapters: [{ id: 'same', title: 'PRIVATE chapter', version: 'v-' + story_id }],
      omissions: [],
      cards: [
        {
          ...at,
          chapter_title: 'PRIVATE chapter',
          index: 0,
          state: 'written',
          plan: { year: 500 - order * 100, notes: 'SECRET' },
          version: 'v-' + story_id,
          words: 5,
        },
      ],
    };
    if (order < 2)
      series.disclosures.push({
        id: 'disclosure-' + story_id,
        at,
        text: order ? 'TWIST' : 'Public clue',
        entry_id: order ? 'entry' : null,
        fact_id: order ? 'fact' : null,
      });
  }
  return {
    version: 'v1',
    storyId: 'first',
    data: { series: [series], tracks: [], overviews: [] },
    busy: false,
    boards,
    board: boards.first,
    tabs: [],
    workspace: {
      project_id: 'p',
      root_path: 'folder',
      resolved_root: 'canonical',
      documents: stories.map((story_id) => ({ story_id, id: 'same', display_order: 1 })),
      stories: stories.map((id) => ({ id, name: 'PRIVATE ' + id, project_id: 'p' })),
      world_entries: [{ id: 'entry', name: 'SECRET', project_id: 'p' }],
    },
    save: async () => true,
    refresh: () => {},
    onOpenPlan: () => {},
    onAdvice: () => {},
  } as unknown as PlanningProps;
}
