/** Exercise story-bounded draft reads, pause/resume and author-controlled evidence actions. */
import { afterEach, expect, it, vi } from 'vitest';
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { EvidenceAnchor } from '../search/story-memory.types';
import type { Work } from './craft.worker';
import { CraftReview } from './craft-review';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
// jsdom has no Worker. Keep the real index, deterministic body versions and async handoff.
vi.mock('./craft.worker?worker', async () => {
  const { CraftIndex } = await import('./craft-index');
  return {
    default: class {
      index?: InstanceType<typeof CraftIndex>;
      onmessage?: (reply: { data: unknown }) => void;
      postMessage(data: Work) {
        const reply =
          'report' in data
            ? (this.index?.report() ?? { findings: [], limits: [] })
            : (this.index ??= new CraftIndex(data.topic)).add({ ...data.chapter, version: 'v1' });
        void Promise.resolve().then(() => this.onmessage?.({ data: reply }));
      }
      terminate() {
        this.onmessage = undefined;
      }
    },
  };
});
const api = vi.mocked(invokeCommand);
const workspace = {
  project_id: 'p',
  root_path: 'folder',
  resolved_root: 'pinned',
  stories: [{ id: 'story', name: 'Voyage', project_id: 'p' }],
  documents: ['one', 'two', 'three', 'four']
    .map((id, i) => ({ id, title: id, kind: 'chapter', story_id: 'story', display_order: i }))
    .concat([
      {
        id: 'two',
        title: 'Foreign chapter',
        kind: 'chapter',
        story_id: 'elsewhere',
        display_order: 0,
      },
    ]),
} as ProjectWorkspace;
const draft = {
  storyId: 'story',
  documentId: 'two',
  title: 'Draft',
  content: '🌊 Wind in the sails.\r\n---\r\nWind in the sails.',
};
const props = {
  workspace,
  storyId: 'story',
  documentId: 'two',
  loadedDocuments: [{ ...draft, storyId: 'elsewhere', content: 'Foreign content' }, draft],
  onAsk: vi.fn(),
  onOpen: vi.fn(),
};
afterEach(() => vi.resetAllMocks());

/** A late read must not continue into subsequent chapters while the author has stopped. */
it('stops after the in-flight chapter and resumes once, counting blank and unreadable omissions', async () => {
  let finish!: (value: unknown) => void;
  api
    .mockReturnValueOnce(
      new Promise((resolve) => {
        finish = resolve;
      }),
    )
    .mockRejectedValueOnce(new Error('private path'));
  render(
    <CraftReview
      {...props}
      loadedDocuments={[
        ...props.loadedDocuments,
        { ...draft, documentId: 'four', title: 'Blank', content: '' },
      ]}
    />,
  );
  fireEvent.change(screen.getByLabelText('Review scope'), { target: { value: 'story' } });
  fireEvent.click(screen.getByText('Start review'));
  expect(api).toHaveBeenCalledWith('read_craft_chapter', {
    path: 'folder',
    project: 'p',
    resolvedRoot: 'pinned',
    story: 'story',
    id: 'one',
  });
  fireEvent.click(screen.getByText('Stop review'));
  finish({
    document_id: 'one',
    story_id: 'story',
    title: 'Opening',
    content: 'One day the sails will glow.',
  });
  await screen.findByText(/Paused · 1 complete · 3 pending/);
  expect(api).toHaveBeenCalledTimes(1);
  fireEvent.click(screen.getByText('Resume review'));
  await screen.findByText(/Finished · 2 complete · 0 pending · 2 omitted/);
  expect(api).toHaveBeenCalledTimes(2);
  expect(api).toHaveBeenLastCalledWith(
    'read_craft_chapter',
    expect.objectContaining({ id: 'three' }),
  );
  fireEvent.click(screen.getByText(/Coverage ·/));
  expect(await screen.findByText(/Draft · open draft · 2 scenes/)).toBeInTheDocument();
  expect(screen.getByText(/Blank · open draft · No prose/)).toBeInTheDocument();
  expect(screen.queryByText(/private path|Foreign content|Foreign chapter/)).toBeNull();
  expect(props.onAsk).not.toHaveBeenCalled();
});

it('marks a refrain intentional, restores it, and checks only its selected passage before asking', async () => {
  render(<CraftReview {...props} />);
  fireEvent.click(screen.getByText('Start review'));
  await screen.findByText(/Finished · 1 complete/);
  expect(api).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Mark intentional refrain'));
  expect(screen.queryByText('Repeated phrase')).toBeNull();
  fireEvent.click(screen.getByText('Set aside (1)'));
  fireEvent.click(screen.getByText('Restore observation'));
  fireEvent.click(screen.getByText('Repetition'));
  expect(screen.getByText('Repeated phrase')).toBeVisible();
  api.mockImplementation(async (_name, args) => {
    const request = args?.request as { anchors: EvidenceAnchor[]; loaded_documents: unknown[] };
    return { results: [{ status: 'current', anchor: request.anchors[0] }] };
  });
  fireEvent.click(screen.getAllByText('Open passage')[0]);
  await waitFor(() => expect(props.onOpen).toHaveBeenCalledTimes(1));
  expect(props.onAsk).not.toHaveBeenCalled();
  fireEvent.click(screen.getAllByText('Ask about this passage')[1]);
  await waitFor(() => expect(props.onAsk).toHaveBeenCalledTimes(1));
  const [question, anchor] = props.onAsk.mock.calls[0];
  expect(question).not.toContain('Wind');
  expect(anchor).toMatchObject({
    quote: 'Wind in the sails',
    start: draft.content.lastIndexOf('Wind'),
    source: { project_id: 'p', story_id: 'story', document_id: 'two' },
  });
  expect(api).toHaveBeenLastCalledWith('validate_story_evidence', {
    request: expect.objectContaining({
      anchors: [anchor],
      loaded_documents: [expect.objectContaining({ content: draft.content, story_id: 'story' })],
    }),
  });
});

it('rejects relocated proof and a changed draft while a current check is in flight', async () => {
  const view = render(<CraftReview {...props} />);
  fireEvent.click(screen.getByText('Start review'));
  await screen.findByText(/Finished · 1 complete/);
  api.mockResolvedValueOnce({ results: [{ status: 'relocated', anchor: null }] });
  fireEvent.click(screen.getAllByText('Open passage')[0]);
  expect(await screen.findByRole('alert')).toHaveTextContent(/source changed/);
  expect(props.onOpen).not.toHaveBeenCalled();
  let finish!: () => void;
  api.mockImplementationOnce(async (_name, args) => {
    const request = args?.request as { anchors: EvidenceAnchor[] };
    await new Promise<void>((resolve) => {
      finish = resolve;
    });
    return { results: [{ status: 'current', anchor: request.anchors[0] }] };
  });
  fireEvent.click(screen.getAllByText('Ask about this passage')[0]);
  view.rerender(<CraftReview {...props} loadedDocuments={[{ ...draft, content: 'Revised' }]} />);
  await act(async () => finish());
  expect(props.onAsk).not.toHaveBeenCalled();
  expect(screen.getByRole('alert')).toHaveTextContent(/source changed/);
});

it('drops a pending read on project switch and refuses a chapter from another story', async () => {
  let finish!: (value: unknown) => void;
  api.mockReturnValueOnce(
    new Promise((resolve) => {
      finish = resolve;
    }),
  );
  const view = render(<CraftReview {...props} documentId="one" />);
  fireEvent.click(screen.getByText('Start review'));
  view.rerender(
    <CraftReview {...props} workspace={{ ...workspace, root_path: 'new' }} documentId="one" />,
  );
  await act(async () =>
    finish({ document_id: 'one', story_id: 'story', title: 'Former', content: 'Private.' }),
  );
  expect(screen.queryByText(/Former|Private|Finished/)).toBeNull();
  api.mockResolvedValueOnce({
    document_id: 'one',
    story_id: 'other',
    title: 'Other',
    content: 'Private.',
  });
  fireEvent.click(screen.getByText('Start review'));
  await screen.findByText(/Finished · 0 complete · 0 pending · 1 omitted/);
  expect(screen.queryByText(/Private/)).toBeNull();
});
/** The question may vary, but it always hands off one current quotation and no instruction to edit. */
it('lets the author choose an advice focus without sending a request or attaching another scene', async () => {
  render(<CraftReview {...props} />);
  fireEvent.click(screen.getByText('Start review'));
  await screen.findByText(/Finished · 1 complete/);
  fireEvent.click(screen.getByText('Repetition'));
  const selector = screen.getByLabelText('Advice focus');
  for (const name of [
    'Pacing',
    'Character development and arcs',
    'Exposition',
    'Scene effectiveness',
  ]) {
    expect(screen.getByRole('option', { name })).toBeInTheDocument();
  }
  fireEvent.change(selector, { target: { value: 'character' } });
  expect(api).not.toHaveBeenCalled();
  expect(props.onAsk).not.toHaveBeenCalled();
  api.mockImplementationOnce(async (_name, args) => {
    const request = args?.request as { anchors: EvidenceAnchor[] };
    return { results: [{ status: 'current', anchor: request.anchors[0] }] };
  });
  fireEvent.click(screen.getAllByText('Ask about this passage')[0]);
  await waitFor(() => expect(props.onAsk).toHaveBeenCalledTimes(1));
  const [question, quote] = props.onAsk.mock.calls[0];
  expect(question).toContain('character arc');
  expect(question).toContain('Give advice only');
  expect(question).not.toContain('Wind');
  expect(quote.quote).toBe('Wind in the sails');
  expect(api).toHaveBeenCalledTimes(1);
  expect(api).toHaveBeenCalledWith('validate_story_evidence', expect.anything());
});
