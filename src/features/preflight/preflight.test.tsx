/** Verify provisional story checks, omission disclosure and ownership using a mock local bridge. */
import { act, fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { newReviewItem, type ReviewData, type ReviewLibrary } from '../review/library';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { StoryPreflight } from './index';
import { remainingWork } from './checks';
import { storyScope, readMetrics, sameScope, type MetricReport } from './snapshot';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const invoke = vi.mocked(invokeCommand);
const workspace = {
  project_id: 'project',
  root_path: '/open',
  resolved_root: '/resolved',
  stories: [
    { id: 's', project_id: 'project' },
    { id: 'other', project_id: 'project' },
  ],
  documents: [
    { story_id: 's', id: 'second', kind: 'chapter', title: 'Second', display_order: 2 },
    { story_id: 's', id: 'first', kind: 'chapter', title: 'First', display_order: 1 },
    { story_id: 'other', id: 'first', kind: 'chapter', title: 'Private sibling', display_order: 1 },
  ],
} as ProjectWorkspace;
const draft = { storyId: 's', documentId: 'first', title: 'First', content: '' };
const report: MetricReport = {
  rows: [
    {
      id: 'first',
      status: 'draft',
      words: 0,
      scenes: 0,
      open: true,
      changed: true,
      visible: false,
      markers: 0,
    },
    {
      id: 'second',
      status: 'final',
      words: 12,
      scenes: 1,
      open: false,
      changed: false,
      visible: true,
      markers: 2,
    },
  ],
  activity: { total: 3, chapters: 1, manual: 1, autosave: 2, damaged: 1 },
  catalog_changed: false,
};

/** Open and deferred items count even if their pass has been marked complete. */
function notebook(): ReviewLibrary {
  const item = {
    ...newReviewItem('s', 'task'),
    id: 't',
    document_id: 'first',
    title: 'Repair timing',
    pass_id: 'p',
  };
  const data: ReviewData = {
    version: 'v',
    passes: [{ id: 'p', status: 'complete', story_id: 's' } as ReviewData['passes'][number]],
    planned_revisions: [],
    planned_warning: null,
    items: [
      { ...item, status: 'deferred' },
      { ...item, id: 't2', title: 'Closed', document_id: 'second', status: 'done' },
      { ...item, id: 'fr', kind: 'feedback', title: 'Private reader note', status: 'reopened' },
      { ...item, id: 'other', title: 'Unrelated', story_id: 'other' },
      {
        ...item,
        id: 'bookmark',
        kind: 'annotation',
        annotation_type: 'bookmark',
        title: 'Location',
      },
    ],
  };
  return { busy: false, error: null, data, save: vi.fn(), refresh: vi.fn() };
}

beforeEach(() => invoke.mockReset());

it('checks current open text, gives real progress and lets each check be disabled independently', async () => {
  invoke.mockResolvedValue(report);
  const onOpenItem = vi.fn(),
    onOpenDocument = vi.fn();
  render(
    <StoryPreflight
      workspace={workspace}
      storyId="s"
      library={notebook()}
      loadedDocuments={[draft, { ...draft, storyId: 'other', content: 'PRIVATE' }]}
      onOpenItem={onOpenItem}
      onOpenDocument={onOpenDocument}
    />,
  );
  expect(invoke).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Run checks' }));
  await screen.findByText('2 of 2 chapters read');
  expect(invoke).toHaveBeenCalledWith('editorial_metrics', {
    request: {
      project_id: 'project',
      project_path: '/open',
      resolved_root: '/resolved',
      story_id: 's',
      saved_only: false,
      chapters: [{ id: 'first', draft: '' }, { id: 'second' }],
    },
  });
  expect(screen.getByText(/1 of 2 tasks closed · 2 unresolved/)).toBeTruthy();
  expect(screen.getByText(/History incomplete/)).toBeTruthy();
  expect(screen.getByText('2 possible placeholders')).toBeTruthy();
  expect(screen.getByText(/Check chapter status · draft/)).toBeTruthy();
  fireEvent.click(screen.getByLabelText('Placeholder text'));
  expect(screen.queryByText('2 possible placeholders')).toBeNull();
  expect(invoke).toHaveBeenCalledTimes(1);
  fireEvent.click(screen.getByRole('button', { name: 'First' }));
  fireEvent.click(screen.getByRole('button', { name: /Repair timing/ }));
  expect(onOpenDocument).toHaveBeenCalledWith('s', 'first');
  expect(onOpenItem).toHaveBeenCalledWith('t');
});

it('checks only selected saved chapters and never renders private note details in a proof', async () => {
  invoke.mockResolvedValue({ ...report, rows: [report.rows[1]] });
  render(
    <StoryPreflight
      workspace={workspace}
      storyId="s"
      library={notebook()}
      loadedDocuments={[{ ...draft, documentId: 'second', content: 'PRIVATE' }]}
      compileScope={{ chapterIds: ['second'], sceneSubsets: true }}
    />,
  );
  fireEvent.click(screen.getByText('Check saved chapters before publishing'));
  fireEvent.click(screen.getByRole('button', { name: 'Run checks' }));
  await screen.findByText('1 of 1 chapter read');
  expect(invoke.mock.calls[0][1]).toMatchObject({
    request: { saved_only: true, chapters: [{ id: 'second' }] },
  });
  expect(JSON.stringify(invoke.mock.calls)).not.toContain('PRIVATE');
  expect(screen.getByText(/Some scenes are excluded/)).toBeTruthy();
  expect(screen.getByText(/1 of 1 task closed · 0 unresolved/)).toBeTruthy();
  expect(screen.queryByText(/Repair timing|Private reader note/)).toBeNull();
});

it('discards a delayed scan when the blank draft changes', async () => {
  let finish!: (report: MetricReport) => void;
  invoke.mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        finish = resolve;
      }),
  );
  const props = { workspace, storyId: 's', library: notebook() };
  const view = render(<StoryPreflight {...props} loadedDocuments={[draft]} />);
  fireEvent.click(screen.getByRole('button', { name: 'Run checks' }));
  view.rerender(
    <StoryPreflight {...props} loadedDocuments={[{ ...draft, content: 'new text' }]} />,
  );
  await act(async () => {
    finish(report);
  });
  expect(screen.getByText(/story changed/)).toBeTruthy();
  expect(screen.queryByText('2 of 2 chapters read')).toBeNull();
});

it('keeps incomplete inputs visible even if all optional checks are off', async () => {
  invoke.mockResolvedValue({
    rows: [
      { id: 'first', omission: 'No file' },
      { id: 'second', omission: 'File too large' },
    ],
    activity: { unavailable: 'No manifest' },
    catalog_changed: true,
  });
  render(
    <StoryPreflight
      workspace={workspace}
      storyId="s"
      library={{ ...notebook(), error: 'Unavailable' }}
    />,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Run checks' }));
  await screen.findByText('0 of 2 chapters read');
  expect(screen.getByText(/Notebook unavailable/)).toBeTruthy();
  for (const box of screen.getAllByRole('checkbox')) fireEvent.click(box);
  expect(screen.getByText(/chapters excluded from totals/)).toBeTruthy();
  expect(screen.getByText(/No file/)).toBeTruthy();
  expect(screen.getByText(/History unavailable/)).toBeTruthy();
  expect(screen.getByText(/could not be matched/)).toBeTruthy();
});

it('marks duplicate or oversized overlays as omissions instead of falling back to disk', async () => {
  const scope = storyScope(workspace, 's', [
    draft,
    draft,
    { ...draft, documentId: 'second', content: '界'.repeat(700000) },
  ]);
  invoke.mockResolvedValue(report);
  await readMetrics(workspace, 's', scope, false);
  expect(invoke.mock.calls[0][1]).toMatchObject({
    request: {
      chapters: [
        { id: 'first', omit: true },
        { id: 'second', omit: true },
      ],
    },
  });
});

it('does not count already imported continuity plans again or guess ambiguous chapter owners', () => {
  const data = notebook().data!;
  const legacy = {
    document_id: 'first',
    issue_id: 'id',
    updated_at: 'now',
    status: 'planned_revision',
  };
  const owned = {
    ...legacy,
    source: {
      project_id: 'project',
      story_id: 's',
      kind: 'manuscript' as const,
      document_id: 'first',
    },
  };
  data.items[0].origin = 'continuity';
  data.items[0].origin_key = 'id';
  data.planned_revisions = [legacy, owned, { ...owned, issue_id: 'other' }];
  expect(remainingWork(data, workspace, 's')).toMatchObject({
    plans: 1,
    ambiguous: 1,
    closed: 1,
    tasks: 2,
  });
});

it('retains the full chapter count across the scan bound and invalidates a changed saved status', () => {
  const documents = Array.from({ length: 501 }, (_, i) => ({
    ...workspace.documents[0],
    id: 'chapter' + i,
    display_order: i,
  }));
  const previous = storyScope({ ...workspace, documents }, 's', []);
  expect(previous.total).toBe(501);
  expect(previous.sources).toHaveLength(500);
  documents[0] = { ...documents[0], status: 'final' };
  expect(sameScope(previous, storyScope({ ...workspace, documents }, 's', []))).toBe(false);
});
