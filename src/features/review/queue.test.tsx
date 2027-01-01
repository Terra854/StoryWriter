/** Queue imports preserve origin, owner, evidence and prior decisions without granting edit rights. */
import { afterEach, expect, it, vi } from 'vitest';
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { ContinuityAuditView } from '../continuity/continuity-audit';
import type {
  ContinuityIssue,
  ContinuityIssueState,
  ContinuityAuditResponse,
} from '../continuity/continuity-audit.types';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { ReviewImports } from './queue-types';
import { ReviewQueue } from './queue';
import { QueueImport } from './queue-import';
import { craftCandidate, continuityCandidate } from './queue-source';
import { newReviewItem, type ReviewLibrary } from './library';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const invoke = vi.mocked(invokeCommand);
const anchor = {
  source: { project_id: 'p', story_id: 's', document_id: 'c', kind: 'manuscript' as const },
  title: 'Chapter',
  field: 'body',
  story_name: 'Story',
  version: 'v1',
  start: 4,
  end: 8,
  quote: 'Gate',
  before: '🌊\r\n',
  after: '',
};
const other = {
  ...anchor,
  source: { ...anchor.source, document_id: 'c2' },
  start: 0,
  end: 4,
  quote: 'Lake',
  before: '',
  title: 'Other',
};
const issue: ContinuityIssue = {
  id: 'finding_abc',
  story_id: 's',
  document_id: 'c',
  verification: 'verified',
  claim_kind: 'internal_contradiction',
  range: { start: 4, end: 8 },
  message: 'Compare the gate and lake.',
  status: 'open',
  severity: 'Warning',
  related_fact_ids: [],
  evidence: [other, anchor],
  dependencies: [anchor, other].map(({ source, field, version }) => ({ source, field, version })),
};
const plan: ContinuityIssueState = {
  plan_key: 'k',
  source: anchor.source,
  decision_key: 'abc',
  document_id: 'c',
  issue_id: issue.id,
  status: 'planned_revision',
  updated_at: '2026-03-31',
  note: 'Check the gate.',
};
const workspace = {
  project_id: 'p',
  root_path: 'selected',
  resolved_root: 'pinned',
  stories: [
    { id: 's', project_id: 'p', name: 'Story' },
    { id: 's2', project_id: 'p', name: 'Other' },
  ],
  documents: [
    { story_id: 's', id: 'c', title: 'Chapter' },
    { story_id: 's', id: 'c2', title: 'Other' },
    { story_id: 's2', id: 'c', title: 'Twin' },
  ],
} as ProjectWorkspace;
const content = '🌊\r\nGate';
const tab = {
  kind: 'manuscript',
  storyId: 's',
  documentId: 'c',
  content,
  diskVersion: 'disk',
  dirty: true,
  generation: 5,
} as OpenDocumentTab;
const data = {
  version: 'v1',
  items: [],
  passes: [],
  planned_revisions: [plan],
  planned_warning: null,
};
const library: ReviewLibrary = {
  data,
  busy: false,
  error: null,
  refresh: vi.fn(),
  save: vi.fn(async () => true),
};
const props: ReviewImports = {
  workspace,
  storyId: 's',
  library,
  tabs: [tab],
  loadedDocuments: [{ storyId: 's', documentId: 'c', content, title: 'Chapter' }],
  onOpenItem: vi.fn(),
};
afterEach(() => vi.clearAllMocks());

/** Returning to a finding may recover typed task notes only against the original evidence. */
it('keeps a queue task draft through activity changes without transferring it to another finding', async () => {
  const { DraftSession, DraftSessionContext } = await import('../workspace/private-drafts');
  const session = new DraftSession();
  const candidate = continuityCandidate(issue)!;
  const show = (originKey: string) => (
    <DraftSessionContext value={session}>
      <QueueImport review={props} candidate={{ ...candidate, originKey }} />
    </DraftSessionContext>
  );
  const ui = render(show('first'));
  fireEvent.click(screen.getByText('Add to review queue'));
  fireEvent.change(screen.getByLabelText('Task note'), { target: { value: 'Author decision' } });
  ui.rerender(<div />);
  ui.rerender(show('second'));
  expect(screen.queryByDisplayValue('Author decision')).toBeNull();
  ui.rerender(show('first'));
  expect(screen.getByLabelText('Task note')).toHaveValue('Author decision');
  fireEvent.click(screen.getByText('Cancel task'));
  expect(session.labels()).toEqual([]);
  expect(library.save).not.toHaveBeenCalled();
});

it('requires explicit import of earlier plans, then routes to the existing item even when closed', async () => {
  const screenView = render(<ReviewQueue {...props} />);
  expect(library.save).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Review earlier plan'));
  expect(screen.getByText(/open task at normal priority/)).toBeVisible();
  expect(library.save).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Import plan'));
  await waitFor(() =>
    expect(library.save).toHaveBeenCalledWith(
      expect.objectContaining({
        action: 'import_plan',
        plan_key: 'k',
        story_id: 's',
        body: 'Check the gate.',
      }),
    ),
  );
  const existing = {
    ...newReviewItem('s', 'task'),
    id: 'old',
    document_id: 'c',
    origin: 'continuity',
    origin_key: issue.id,
    title: 'Committed',
    status: 'done' as const,
  };
  screenView.rerender(
    <ReviewQueue {...props} library={{ ...library, data: { ...data, items: [existing] } }} />,
  );
  expect(screen.queryByText('Review earlier plan')).toBeNull();
  fireEvent.click(screen.getAllByText('Open task')[0]);
  expect(props.onOpenItem).toHaveBeenCalledWith('old', 's');
  expect(library.save).toHaveBeenCalledTimes(1);
});
it('blocks ambiguous legacy owners and keeps foreign or unverified decisions out of import actions', () => {
  const decisions = [
    { ...plan, source: null, decision_key: null },
    { ...plan, plan_key: 'other', source: { ...anchor.source, project_id: 'wrong' } },
    { ...plan, plan_key: 'resolved', status: 'resolved' },
  ];
  render(
    <ReviewQueue
      {...props}
      library={{ ...library, data: { ...data, planned_revisions: decisions } }}
    />,
  );
  expect(screen.queryByText('Review earlier plan')).toBeNull();
  expect(screen.getByText(/cannot identify one chapter/i)).toBeVisible();
  expect(library.save).not.toHaveBeenCalled();
});
it('rechecks the quotes and saves a high-rated model interpretation at normal priority', async () => {
  const candidate = continuityCandidate({ ...issue, severity: 'High' })!;
  expect(candidate.anchor).toBe(anchor);
  expect(continuityCandidate({ ...issue, dependencies: [] })).toBeNull();
  expect(continuityCandidate({ ...issue, verification: 'disputed' })).toBeNull();
  expect(continuityCandidate({ ...issue, evidence: [anchor] })).toBeNull();
  invoke.mockResolvedValueOnce({
    dependencies_current: true,
    results: [anchor, other].map((a) => ({ status: 'current', anchor: a })),
  });
  render(<QueueImport review={props} candidate={candidate} />);
  fireEvent.click(screen.getByText('Add to review queue'));
  expect(screen.getByLabelText('Task priority')).toHaveValue('normal');
  expect(screen.getByText(/You decide whether these passages conflict/)).toBeVisible();
  expect(screen.queryByText(/Verified continuity finding/)).toBeNull();
  expect(library.save).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Create review task'));
  await waitFor(() =>
    expect(library.save).toHaveBeenCalledWith(
      expect.objectContaining({
        action: 'save_item',
        item: expect.objectContaining({
          kind: 'task',
          story_id: 's',
          document_id: 'c',
          origin: 'continuity',
          origin_key: 'finding_abc',
          priority: 'normal',
          body: 'Model interpretation for review — ' + issue.message,
          provenance: 'Continuity review · Quotations matched · Model interpretation',
          evidence: [other],
          dependencies: issue.dependencies,
        }),
        target: {
          story_id: 's',
          document_id: 'c',
          disk_version: 'disk',
          content,
          start: 4,
          end: 8,
          quote: 'Gate',
        },
      }),
    ),
  );
  expect(invoke).toHaveBeenCalledTimes(1);
});

/** Only the author can promote an item, even when the model ranks it as informational. */
it('keeps the author’s priority choice while editing a task note', async () => {
  invoke.mockResolvedValueOnce({
    dependencies_current: true,
    results: [anchor, other].map((a) => ({ status: 'current', anchor: a })),
  });
  render(<QueueImport review={props} candidate={continuityCandidate({ ...issue, severity: 'Info' })!} />);
  fireEvent.click(screen.getByText('Add to review queue'));
  fireEvent.change(screen.getByLabelText('Task priority'), { target: { value: 'high' } });
  fireEvent.change(screen.getByLabelText('Task note'), { target: { value: 'I want to check this.' } });
  fireEvent.click(screen.getByText('Create review task'));
  await waitFor(() => expect(library.save).toHaveBeenCalledWith(expect.objectContaining({
    item: expect.objectContaining({ priority: 'high', body: 'I want to check this.' }),
  })));
});
it('rejects a changed supporting quote and a tab switch during validation', async () => {
  const candidate = craftCandidate(
    {
      kind: 'repeat',
      title: 'Repeated',
      detail: '2 occurrences',
      passages: [
        { scene: 1, anchor },
        { scene: 2, anchor: other },
      ],
    },
    'Partial scan',
  );
  const view = render(<QueueImport review={props} candidate={candidate} />);
  fireEvent.click(screen.getByText('Add to review queue'));
  invoke.mockResolvedValueOnce({
    dependencies_current: true,
    results: [
      { status: 'current', anchor },
      { status: 'relocated', anchor: other },
    ],
  });
  fireEvent.click(screen.getByText('Create review task'));
  expect(await screen.findByRole('alert')).toHaveTextContent(/changed|stale/i);
  expect(library.save).not.toHaveBeenCalled();
  let finish!: (v: unknown) => void;
  invoke.mockReturnValueOnce(
    new Promise((resolve) => {
      finish = resolve;
    }),
  );
  fireEvent.click(screen.getByText('Create review task'));
  await waitFor(() => expect(invoke).toHaveBeenCalledTimes(2));
  view.rerender(
    <QueueImport
      review={{ ...props, tabs: [{ ...tab, content: 'Changed', generation: 6 }] }}
      candidate={candidate}
    />,
  );
  await act(async () =>
    finish({
      dependencies_current: true,
      results: [anchor, other].map((a) => ({ status: 'current', anchor: a })),
    }),
  );
  expect(library.save).not.toHaveBeenCalled();
});
it('filters author items and reader feedback, and opens each with its own story', () => {
  const author = { ...newReviewItem('s', 'annotation'), id: 'author', title: 'Author bookmark' };
  const feedback = {
    ...newReviewItem('s2', 'feedback'),
    id: 'external',
    title: 'Reader question',
    origin: 'feedback',
    origin_key: 'fb',
  };
  const suggestion = {
    ...newReviewItem('s', 'task'),
    id: 'proposed',
    title: 'Proposed paragraph',
    origin: 'suggestion',
    origin_key: 'edit',
  };
  render(
    <ReviewQueue
      {...props}
      library={{ ...library, data: { ...data, items: [author, feedback, suggestion] } }}
    />,
  );
  expect(screen.getByText('Author bookmark')).toBeVisible();
  expect(screen.getByText('Proposed paragraph')).toBeVisible();
  expect(screen.queryByText('Reader question')).toBeNull();
  fireEvent.change(screen.getByLabelText('Queue scope'), { target: { value: 'all' } });
  fireEvent.change(screen.getByLabelText('Item source'), { target: { value: 'feedback' } });
  expect(screen.queryByText('Author bookmark')).toBeNull();
  expect(screen.queryByText('Check the gate.')).toBeNull();
  fireEvent.click(screen.getByText('Open feedback'));
  expect(props.onOpenItem).toHaveBeenCalledWith('external', 's2');
  fireEvent.change(screen.getByLabelText('Item source'), { target: { value: 'author' } });
  expect(screen.queryByText('Reader question')).toBeNull();
  fireEvent.click(screen.getByText('Open annotation'));
  expect(props.onOpenItem).toHaveBeenCalledWith('author', 's');
});
it('reviews a planned interpretation without silently updating its original decision', () => {
  const result = {
    workspace,
    parsed_response: { status: 'success', user_visible_text: 'The gate proves a conflict.' },
    prepared_request: {},
    retrieval_steps: [],
    issues: [{ ...issue, status: 'planned_revision', severity: 'High' }],
  } as unknown as ContinuityAuditResponse;
  const view = render(
    <ContinuityAuditView review={props} result={result} activeDocument={null} onRun={vi.fn()} />,
  );
  fireEvent.click(screen.getByText(/Planned revisions in this audit/));
  expect(screen.getByText('Model interpretation')).toBeVisible();
  expect(screen.queryByText('The gate proves a conflict.')).toBeNull();
  fireEvent.click(screen.getByText('Add to review queue'));
  expect(screen.getByLabelText('Task priority')).toHaveValue('normal');
  expect(screen.getByText('Create review task')).toBeVisible();
  expect(invoke).not.toHaveBeenCalled();
  expect(library.save).not.toHaveBeenCalled();
  view.rerender(
    <ContinuityAuditView
      review={props}
      result={result}
      activeDocument={null}
      onRun={vi.fn()}
      staleIssueIds={[issue.id]}
    />,
  );
  expect(screen.queryByText('Create review task')).toBeNull();
  expect(screen.queryByText('Add to review queue')).toBeNull();
});

it('reads a closed chapter under the pinned root and rejects a chapter from another story', async () => {
  const candidate = craftCandidate(
    {
      kind: 'scene',
      title: 'Pacing',
      detail: 'Check rhythm',
      passages: [{ scene: 1, anchor: other }],
    },
    '1 of 2 chapters reviewed',
  );
  invoke.mockResolvedValueOnce({
    story_id: 's2',
    document_id: 'c2',
    content: 'Lake',
    disk_version: 'sibling',
  });
  render(<QueueImport review={props} candidate={candidate} />);
  fireEvent.click(screen.getByText('Add to review queue'));
  fireEvent.click(screen.getByText('Create review task'));
  await screen.findByRole('alert');
  expect(invoke).toHaveBeenCalledWith('read_craft_chapter', {
    path: 'selected',
    project: 'p',
    resolvedRoot: 'pinned',
    story: 's',
    id: 'c2',
  });
  expect(library.save).not.toHaveBeenCalled();
});
it('blocks duplicated plan tokens but allows one unique legacy owner', () => {
  const earlier = {
    ...plan,
    source: null,
    decision_key: null,
    document_id: 'c2',
    plan_key: 'unique',
  };
  const view = render(
    <ReviewQueue
      {...props}
      library={{ ...library, data: { ...data, planned_revisions: [earlier, earlier] } }}
    />,
  );
  expect(screen.queryByText('Review earlier plan')).toBeNull();
  view.rerender(
    <ReviewQueue
      {...props}
      library={{ ...library, data: { ...data, planned_revisions: [earlier] } }}
    />,
  );
  expect(screen.getByText('Review earlier plan')).toBeVisible();
  expect(library.save).not.toHaveBeenCalled();
});

it('shows a stale dependency without preventing inspection of the historical task', async () => {
  const item = {
    ...newReviewItem('s', 'task'),
    id: 'captured',
    title: 'Captured',
    origin: 'continuity',
    provenance: 'Verified continuity finding · High',
    origin_key: issue.id,
    document_id: 'c',
    anchor,
    evidence: [other],
    dependencies: issue.dependencies!,
  };
  invoke.mockResolvedValueOnce({
    dependencies_current: false,
    results: [anchor, other].map((a) => ({ status: 'current', anchor: a })),
  });
  render(<ReviewQueue {...props} library={{ ...library, data: { ...data, items: [item] } }} />);
  expect(screen.getByText(/Earlier model interpretation/)).toBeVisible();
  expect(screen.queryByText(/Verified continuity finding/)).toBeNull();
  fireEvent.click(screen.getByText('Details and sources'));
  fireEvent.click(screen.getByText('Check sources'));
  expect(await screen.findByText(/A source changed/)).toBeVisible();
  expect(library.save).not.toHaveBeenCalled();
  expect(invoke).toHaveBeenCalledWith('validate_story_evidence', {
    request: expect.objectContaining({
      anchors: [anchor, other],
      dependencies: issue.dependencies,
    }),
  });
});
