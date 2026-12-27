/** Review a synthetic assistant proposal across stale, moved and unavailable source versions. */
import { expect, it, vi } from 'vitest';
import { validateStoryEvidence } from '../features/search/project-search.api';
import { bindEditEvidence, checkEditEvidence } from './edit-evidence';

vi.mock('../features/search/project-search.api', () => ({ validateStoryEvidence: vi.fn() }));

it('requires the exact supplied excerpt and approval interpretation, even on a reopened edit', async () => {
  const anchor = {
    source: {
      project_id: 'project',
      kind: 'world_entry' as const,
      document_id: 'map',
      story_id: null,
    },
    version: 'one',
    field: 'body',
    start: 0,
    end: 5,
    quote: 'North',
    before: '',
    after: '',
    title: 'Map',
    story_name: null,
  };
  const metadata = {
    evidence: [{ reason: 'matching words', anchor }],
    evidence_dependencies: [{ source: anchor.source, field: 'metadata', version: 'two' }],
  };
  const binding = bindEditEvidence(metadata, 'scene1');
  const verify = vi.mocked(validateStoryEvidence);
  expect(await checkEditEvidence('project', binding, 'scene2', [])).toBe(false);
  expect(verify).not.toHaveBeenCalled();
  verify.mockResolvedValueOnce({
    dependencies_current: true,
    results: [{ status: 'current', anchor }],
  });
  expect(await checkEditEvidence('project', binding, 'scene1', [])).toBe(true);
  expect(verify).toHaveBeenCalledWith('project', [anchor], metadata.evidence_dependencies, []);
  verify.mockResolvedValueOnce({
    dependencies_current: true,
    results: [{ status: 'relocated', anchor }],
  });
  expect(await checkEditEvidence('project', binding, 'scene1', [])).toBe(false);
  verify.mockResolvedValueOnce({
    dependencies_current: false,
    results: [{ status: 'current', anchor }],
  });
  expect(await checkEditEvidence('project', binding, 'scene1', [])).toBe(false);
  verify.mockRejectedValueOnce(new Error('read failed'));
  expect(await checkEditEvidence('project', binding, 'scene1', [])).toBe(false);
});
