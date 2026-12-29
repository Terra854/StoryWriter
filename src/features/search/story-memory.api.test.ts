/** Exercise the desktop search, navigation and audit guards without a provider or project. */
import { expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import {
  validateContinuityIssue,
  validateContinuityIssues,
  updateContinuityIssueState,
} from '../continuity/continuity-audit.api';
import {
  emptyProjectSearchFilters,
  searchProject,
  validateStoryEvidence,
} from './project-search.api';
import type { ContinuityIssue } from '../continuity/continuity-audit.types';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const bridge = vi.mocked(invokeCommand);
const source = {
  project_id: 'p',
  kind: 'manuscript' as const,
  story_id: 'second',
  document_id: 'chapter-1',
};
const anchor = {
  source,
  version: 'v',
  field: 'body',
  start: 9,
  end: 13,
  quote: 'Nara',
  before: '🌊 Élan. ',
  after: '.',
  title: 'Opening',
  story_name: 'Second',
};
const blank = {
  storyId: 'first',
  documentId: 'chapter-1',
  title: 'Opening',
  content: '',
  targetType: 'manuscript' as const,
};
const issue: ContinuityIssue = {
  story_id: 'second',
  document_id: 'chapter-1',
  id: 'issue',
  verification: 'verified',
  claim_kind: 'record_conflict',
  range: { start: anchor.start, end: anchor.end },
  evidence: [
    anchor,
    { ...anchor, source: { ...source, kind: 'world_entry', story_id: null, document_id: 'person' } },
  ],
  dependencies: [{ source, field: 'title', version: 't' }],
  severity: 'Info',
  message: 'Compare.',
  status: 'open',
  related_fact_ids: [],
};

it('keeps blank sibling overlays, independent occurrences and original Unicode coordinates', async () => {
  bridge.mockResolvedValueOnce({
    page: 2,
    total: 22,
    coverage: { searched: 2, failed: [] },
    results: [anchor, { ...anchor, start: 22, end: 26 }].map((item) => ({
      anchor: item,
      reason: 'Exact',
      snippet: 'Nara',
      score: 12,
    })),
  });
  const response = await searchProject('project', {
    query: 'Nara',
    semantic: true,
    filters: emptyProjectSearchFilters(),
    page: 2,
    loadedDocuments: [blank],
  });
  expect(bridge).toHaveBeenLastCalledWith('search_story_memory', {
    request: expect.objectContaining({
      page: 2,
      page_size: 20,
      semantic: true,
      verify_open_chapters: true,
      loaded_documents: [expect.objectContaining({ story_id: 'first', content: '' })],
    }),
  });
  expect(response.results[0]).toMatchObject({
    matchStart: 9,
    matchEnd: 13,
    storyId: 'second',
    isOpenEditorVersion: false,
  });
  expect(response.results[0].id).not.toBe(response.results[1].id);
});

it('opts into strict scene search unless the writer requests broader prose', async () => {
  for (const strictScene of [undefined, false]) {
    bridge.mockResolvedValueOnce({ results: [], total: 0, page: 1 });
    await searchProject('project', {
      query: 'map',
      temporal: { mode: 'scene', cutoff: 5 },
      strictScene,
      filters: emptyProjectSearchFilters(),
    });
    expect(bridge).toHaveBeenLastCalledWith('search_story_memory', {
      request: expect.objectContaining({ strict_scene: strictScene ?? true }),
    });
  }
});

it('preserves independent scene policies when validating identical citations together', async () => {
  const fact = { ...source, kind: 'world_fact' as const, story_id: null };
  const groups = [4, 5].map((cutoff) => ({
    ...issue,
    evidence: [anchor, { ...anchor, source: fact, field: 'cargo' }],
    dependencies: [
      {
        source: fact,
        field: 'metadata:cargo',
        version: 'same',
        authority: { mode: 'scene' as const, cutoff, viewpoint_id: 'reader' },
      },
    ],
  }));
  bridge.mockResolvedValueOnce(
    groups.map((group, i) => ({
      results: group.evidence.map((anchor) => ({ status: 'current', anchor })),
      dependencies_current: i === 1,
    })),
  );
  expect(await validateContinuityIssues('project', groups, [])).toEqual([false, true]);
  expect(bridge).toHaveBeenLastCalledWith('validate_story_groups', {
    projectPath: 'project',
    loadedDocuments: [],
    groups: groups.map(({ evidence, dependencies }) => ({ anchors: evidence, dependencies })),
  });
});

it('allows relocated jumps but requires fresh anchors and supporting metadata for actions', async () => {
  const changed = {
    results: [{ status: 'relocated', anchor: { ...anchor, start: 12, end: 16 } }],
    dependencies_current: true,
  };
  bridge.mockResolvedValueOnce(changed);
  expect((await validateStoryEvidence('project', [anchor], [], [blank])).results[0].status).toEqual(
    'relocated',
  );
  bridge.mockResolvedValueOnce(changed);
  expect(await validateContinuityIssue('project', issue, [blank])).toBe(false);
  bridge.mockResolvedValueOnce({
    results: issue.evidence!.map((anchor) => ({ status: 'current', anchor })),
    dependencies_current: false,
  });
  expect(await validateContinuityIssue('project', issue, [blank])).toBe(false);
  bridge.mockResolvedValueOnce({
    results: issue.evidence!.map((anchor) => ({ status: 'current', anchor })),
    dependencies_current: true,
  });
  expect(await validateContinuityIssue('project', issue, [blank])).toBe(true);
  await updateContinuityIssueState('project', 'chapter-1', 'issue', 'ignored', null, issue, [
    blank,
  ]);
  expect(bridge).toHaveBeenLastCalledWith('update_continuity_issue_state', {
    request: expect.objectContaining({
      story_id: 'second',
      issue,
      loaded_documents: [expect.objectContaining({ story_id: 'first', content: '' })],
    }),
  });
});

/** Changing only the authored order must reach native search and the authority recheck. */
it('keeps an ordered cutoff of zero on strict search and evidence refresh', async () => {
  const temporal = { mode: 'scene' as const, cutoff: 5, cutoff_order: 0, viewpoint_id: 'reader' };
  bridge.mockResolvedValueOnce({ results: [], total: 0, page: 1 });
  await searchProject('project', { query: 'signal', temporal, filters: emptyProjectSearchFilters() });
  expect(bridge).toHaveBeenLastCalledWith('search_story_memory', {
    request: expect.objectContaining({ strict_scene: true, temporal }),
  });
  const group = {
    ...issue,
    dependencies: [{ source, field: 'scene_structure', version: 'v', authority: temporal }],
  };
  bridge.mockResolvedValueOnce([{ results: [], dependencies_current: true }]);
  await validateContinuityIssues('project', [group], []);
  expect(bridge).toHaveBeenLastCalledWith(
    'validate_story_groups',
    expect.objectContaining({
      groups: [expect.objectContaining({ dependencies: group.dependencies })],
    }),
  );
});
