/** Exercise local discovery, bounded rendering, precise usage navigation and source invalidation. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, afterEach, it, expect, vi } from 'vitest';
import { createHash, webcrypto } from 'node:crypto';
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ProjectWorkspace,
  ProjectDocumentContent,
  WorkspaceWorldEntry,
  WorkspaceWorldCategory,
} from '../workspace/projectWorkspace.types';
import type { EvidenceAnchor } from '../search/story-memory.types';
import { WorldLibrary } from './world-library';
import { WorldUsage } from './world-usage';
import { usageCatalog, usageInChapter } from './world-usage-index';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
// Simulate structured worker delivery, retaining the real matcher, UTF-16 ranges and SHA-256.
vi.mock('./world-usage.worker?worker', async () => {
  const { usageInChapter } = await import('./world-usage-index');
  return {
    default: class {
      catalog: WorkspaceWorldEntry[] = [];
      entryId = '';
      onmessage?: (event: { data: unknown }) => void;
      postMessage(
        data:
          | { catalog: WorkspaceWorldEntry[]; entryId: string }
          | { chapter: ProjectDocumentContent; storyName: string },
      ) {
        if ('catalog' in data) {
          this.catalog = data.catalog;
          this.entryId = data.entryId;
          return;
        }
        void usageInChapter(this.catalog, this.entryId, data.chapter, data.storyName).then(
          (report) => this.onmessage?.({ data: report }),
        );
      }
      terminate() {
        this.onmessage = undefined;
      }
    },
  };
});

/** Duplicate names and overlapping aliases must remain identifiable by owner. */
function entry(id: string, name: string, aliases: string[] = []): WorkspaceWorldEntry {
  return {
    project_id: 'p',
    id,
    name,
    aliases,
    category_id: 'people',
    status: 'draft',
    summary: '',
    notes_path: '',
    pinned: false,
  };
}
const entries = [entry('a', 'Mara', ['Mae', 'Fox']), entry('b', 'Fox')];
const text = '🚣 Fox met Mae.\r\nFox sailed.';
const doc = {
  story_id: 'first',
  document_id: 'same',
  title: 'Opening',
  disk_version: 'saved',
  content: text,
  entity_links: [
    {
      id: 'chosen',
      entry_id: 'a',
      document_id: 'same',
      text: 'Fox',
      range_start: 3,
      range_end: 6,
      status: 'verified',
    },
  ],
} as ProjectDocumentContent;
const workspace = {
  project_id: 'p',
  root_path: 'root',
  resolved_root: 'verified',
  world_entries: entries,
  stories: [
    { id: 'first', name: 'Voyage' },
    { id: 'next', name: 'Crossing' },
  ],
  documents: [
    { story_id: 'first', id: 'same', title: 'Opening' },
    { story_id: 'next', id: 'same', title: 'Other' },
  ],
} as ProjectWorkspace;
const api = vi.mocked(invokeCommand);
beforeEach(() => {
  vi.stubGlobal('crypto', webcrypto);
  api.mockReset();
});
afterEach(() => vi.unstubAllGlobals());

it('mounts at most forty rows for 5000 entries, finds aliases and draft titles, and exposes missing categories', () => {
  const rows = Array.from({ length: 5000 }, (_, i) => entry('e' + i, 'Person ' + i));
  rows.push({ ...entry('copy', 'Person 4000', ['Café']), category_id: 'deleted' });
  render(
    <WorldLibrary
      entries={rows}
      titles={new Map([['world-entry:e10', 'Renamed']])}
      categories={[{ id: 'people', name: 'People' } as WorkspaceWorldCategory]}
      renderGroup={({ category, rows }) => (
        <section key={category?.id ?? 'unassigned'}>
          <h3>{category?.name ?? 'Unassigned'}</h3>
          {rows.map(({ entry, detail }) => (
            <p key={entry.id}>
              {entry.name} {detail}
            </p>
          ))}
        </section>
      )}
    />,
  );
  expect(screen.getAllByRole('paragraph')).toHaveLength(40);
  fireEvent.click(screen.getByText('Next entries'));
  expect(screen.getByText('Person 40')).toBeVisible();
  const input = screen.getByRole('searchbox');
  fireEvent.change(input, { target: { value: 'CAFE\u0301' } });
  expect(screen.getByText('Unassigned')).toBeVisible();
  expect(screen.getByText(/Alias · Café · copy/)).toBeVisible();
  fireEvent.change(input, { target: { value: 'Renamed' } });
  expect(screen.getAllByRole('paragraph')).toHaveLength(1);
  expect(screen.getByText('Person 10')).toBeVisible();
});

it('qualifies links and inferred names, omits ambiguous aliases, and bounds even high-frequency results', async () => {
  const result = await usageInChapter(entries, 'a', doc, 'Voyage');
  expect(result).toMatchObject({ explicit: 1, inferred: 1, ambiguous: 1, unresolved: 0 });
  expect(result.hits[0].anchor).toMatchObject({
    start: 3,
    end: 6,
    quote: 'Fox',
    version: createHash('sha256').update(text).digest('hex'),
  });
  const repeated = await usageInChapter(
    entries,
    'a',
    { ...doc, entity_links: [], content: 'Mae '.repeat(800) },
    'Voyage',
  );
  expect(repeated.inferred).toBe(800);
  expect(repeated.hits).toHaveLength(8);
});

it('reports unreadable siblings and rechecks the correct story and saved version before every jump', async () => {
  let disk = 'saved',
    current = workspace;
  const open = vi.fn(async () => true);
  api.mockImplementation(async (command, args) => {
    if (command === 'get_workspace_summary') return current;
    if (command === 'read_craft_chapter') {
      if (args?.story === 'next') throw new Error('not readable');
      return { ...doc, disk_version: disk };
    }
    if (command === 'validate_story_evidence') {
      const request = args?.request as { anchors: EvidenceAnchor[] };
      return { results: [{ status: 'current', anchor: request.anchors[0] }] };
    }
    throw new Error(String(command));
  });
  render(<WorldUsage workspace={workspace} entryId="a" onOpen={open} />);
  expect(api).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Check usage'));
  expect(await screen.findByText(/Incomplete coverage.*Crossing \/ Other/)).toBeVisible();
  expect(screen.getByText(/1 explicit · 1 inferred · 1 ambiguous/)).toBeVisible();
  const click = () => fireEvent.click(screen.getByRole('button', { name: /Inferred/ }));
  click();
  await waitFor(() => expect(open).toHaveBeenCalledTimes(1));
  expect(open).toHaveBeenCalledWith(
    expect.objectContaining({
      source: { project_id: 'p', story_id: 'first', document_id: 'same', kind: 'manuscript' },
      quote: 'Mae',
    }),
  );
  disk = 'link changed without prose edits';
  click();
  expect(await screen.findByRole('alert')).toHaveTextContent('Refresh usage');
  disk = 'saved';
  current = { ...workspace, world_entries: [...entries, entry('new', 'Mae')] };
  click();
  await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent('Refresh usage'));
  expect(open).toHaveBeenCalledTimes(1);
});

it('reads only one page at a time and cancels pending reads without publishing late hits', async () => {
  const library = {
    ...workspace,
    documents: Array.from({ length: 11 }, (_, index) => ({
      ...workspace.documents[0],
      id: String(index),
    })),
  };
  let release: (doc: ProjectDocumentContent) => void = () => {};
  const pending = new Promise<ProjectDocumentContent>((resolve) => {
    release = resolve;
  });
  api.mockImplementation(async (_, args) =>
    args?.id === '8' ? pending : { ...doc, document_id: args?.id },
  );
  render(<WorldUsage workspace={library} entryId="a" onOpen={vi.fn()} />);
  fireEvent.click(screen.getByText('Check usage'));
  expect(await screen.findByText(/Chapters 1–8 of 11/)).toBeVisible();
  expect(api).toHaveBeenCalledTimes(8);
  fireEvent.click(screen.getByText('Next chapters'));
  expect(api).toHaveBeenCalledTimes(9);
  fireEvent.click(screen.getByText('Cancel check'));
  release({ ...doc, document_id: '8' });
  await pending;
  expect(screen.queryByText(/Chapters 9–11/)).not.toBeInTheDocument();
  expect(screen.getByText('Check usage')).toBeEnabled();
  expect(api).toHaveBeenCalledTimes(9);
});

it('revalidates the same library after a local append and a differently ordered disk read', () => {
  const reversed = { ...workspace, world_entries: [...entries].reverse() };
  expect(usageCatalog(reversed, 'a')).toEqual(usageCatalog(workspace, 'a'));
});
