/** Exercise the live review dialog and its final owner, source and checkpoint checks. */
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { useAppStore } from '../../store';
import { createOpenDocumentTab } from './multiple-document-tabs.store';
import { useDraftProtection } from './use-draft-protection';
import { DraftReviewDialog } from './draft-review';
import { recoveryAncestor, previewConflictMerge } from './conflict-merge';

const bridge = vi.hoisted(() => ({
  recoverEditorDraft: vi.fn(),
  readProjectDocument: vi.fn(),
  getWorkspaceSummary: vi.fn(),
  readWorldTab: vi.fn(),
}));
vi.mock('./edit-manuscript-text.api', () => bridge);
vi.mock('../world/edit-world-entries.api', () => bridge);
vi.mock('../workspace/projectWorkspace.api', () => bridge);

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
  useAppStore.getState().setProject(null);
});

/** A moved folder and a clone may share an ID but cannot share retry authority. */
it('distinguishes the original checkpoint folder from the open project during comparison', () => {
  const saved = { id: 'story:one', title: 'Start', content: 'On disk', diskVersion: 'v1' };
  const review = { saved, draft: { ...saved, content: 'Recovered', origin: '/original' } };
  const props = { review, canRestore: true, onChoice: vi.fn() };
  const { rerender } = render(<DraftReviewDialog {...props} projectPath="/moved" />);
  expect(screen.getByRole('note')).toHaveTextContent('/moved');
  expect(screen.getByRole('note')).toHaveTextContent('Save All reports');
  expect(screen.getByDisplayValue('On disk')).toHaveAttribute('readonly');
  expect(screen.getByDisplayValue('Recovered')).toHaveAttribute('readonly');
  rerender(<DraftReviewDialog {...props} projectPath="/original" />);
  expect(screen.queryByRole('note')).toBeNull();
  expect(props.onChoice).not.toHaveBeenCalled();
});

/** A second crash after recovery must keep the original ancestor paired with its version.
 * The displayed clean baseline comes from disk, never from the checkpoint payload. */
it('preserves the verified ancestor when checkpointing a restored tab for another restart', async () => {
  const project = { id: 'project', path: '/work', name: 'Novel', metadata: {} };
  useAppStore.getState().setProject(project);
  bridge.recoverEditorDraft.mockResolvedValue(null);
  const disk = createOpenDocumentTab({
    storyId: 'story',
    documentId: 'one',
    title: 'One',
    content: 'a\nB',
    diskVersion: 'v2',
  });
  const original = {
    ...disk,
    diskVersion: 'v1',
    savedContent: 'a\nb',
    baselineVersion: 'v1',
    content: 'A\nb',
    dirty: true,
  };
  const recovered = { ...original, ...recoveryAncestor(disk, original) };
  const latest = { current: [recovered] };
  const failures = { current: new Map<string, string>() };
  function Review() {
    const { status } = useDraftProtection(
      project,
      latest.current,
      latest,
      disk.id,
      vi.fn(),
      vi.fn(),
      failures,
    );
    return status;
  }
  render(<Review />);
  fireEvent.click(screen.getByRole('button', { name: 'Protecting draft…' }));
  await screen.findByText('Draft protected');
  const copy = bridge.recoverEditorDraft.mock.calls.find(([, action]) => action === 'write')?.[2];
  expect(copy).toMatchObject({ savedContent: 'a\nb', baselineVersion: 'v1', diskVersion: 'v1' });
  const reopened = { ...original, ...recoveryAncestor(disk, copy) };
  expect(reopened.savedContent).toBe('a\nB');
  expect(previewConflictMerge(reopened, disk)).toBe('A\nB');
});

/** Keep stable tab references, like App's synchronous latest-tabs ref. */
function openReview(world = false) {
  const project = { id: 'project', path: '/work', name: 'Novel', metadata: {} };
  useAppStore.getState().setProject(project);
  const tab = {
    ...createOpenDocumentTab({
      ...(world
        ? {
            kind: 'worldEntry' as const,
            entryId: 'one',
            metadataVersion: 'meta',
            factsVersion: 'facts',
          }
        : { storyId: 'story', documentId: 'one' }),
      title: 'One',
      content: 'a\nb\nc',
      diskVersion: 'base',
    }),
    content: 'A\nb\nC',
    dirty: true,
  };
  const latest = { current: [tab] };
  const failures = { current: new Map([[tab.id, 'save_conflict']]) };
  const restore = vi.fn(),
    report = vi.fn();
  bridge.getWorkspaceSummary.mockResolvedValue({ project_id: project.id, resolved_root: '/work' });
  bridge.recoverEditorDraft.mockResolvedValue(null);
  function Review() {
    const { status, dialog } = useDraftProtection(
      project,
      latest.current,
      latest,
      tab.id,
      restore,
      report,
      failures,
      '/work',
    );
    return (
      <>
        {status}
        {dialog}
      </>
    );
  }
  render(<Review />);
  fireEvent.click(screen.getByText('Compare with disk'));
  return { tab, restore, failures };
}

/** The second read must exactly match what the author agreed to discard edits against. */
it.each([
  { disk_version: 'different' },
  { title: 'Renamed' },
  { content: 'Newer text' },
  { entity_links: [{ id: 'new' }] },
  { story_id: 'other' },
])('keeps the draft and checkpoint when the reload snapshot changes by %j', async (change) => {
  const saved = {
    story_id: 'story',
    document_id: 'one',
    disk_version: 'disk',
    title: 'One',
    content: 'a\nB\nc',
  };
  bridge.readProjectDocument
    .mockResolvedValueOnce(saved)
    .mockResolvedValueOnce({ ...saved, ...change });
  const { restore, failures } = openReview();
  fireEvent.click(await screen.findByText('Discard edits and reload'));
  await screen.findByRole('status');
  expect(bridge.readProjectDocument).toHaveBeenCalledTimes(2);
  expect(restore).not.toHaveBeenCalled();
  expect(failures.current.size).toBe(1);
  expect(bridge.recoverEditorDraft.mock.calls.some((call) => call[1] === 'clear')).toBe(false);
});

/** The second world read binds provenance to the proposed combined buffer and exact sidecars. */
it('requires a decision on each overlap and rechecks the resulting world text before adoption', async () => {
  const saved = {
    entry: { id: 'one', project_id: 'project', name: 'One' },
    disk_version: 'new',
    metadata_version: 'meta',
    facts_version: 'facts-2',
    notes: 'X\nb\nY',
    fact_count: 2,
    citation_count: 1,
  };
  bridge.readWorldTab.mockResolvedValue(saved);
  const { restore, tab } = openReview(true);
  const open = await screen.findByText('Open merged draft');
  expect(open).toBeDisabled();
  expect(screen.getByText(/Fact records changed/)).toBeVisible();
  fireEvent.click(screen.getAllByRole('radio', { name: /Use draft/ })[0]);
  expect(open).toBeDisabled();
  fireEvent.click(screen.getAllByRole('radio', { name: /Use saved/ })[1]);
  expect(screen.getByLabelText('Merged preview')).toHaveValue('A\nb\nY');
  fireEvent.click(open);
  await waitFor(() => expect(restore).toHaveBeenCalledOnce());
  expect(bridge.readWorldTab).toHaveBeenLastCalledWith('/work', 'one', 'project', '/work', {
    diskVersion: 'new',
    loadedDocuments: [
      {
        storyId: 'world-entry',
        documentId: 'one',
        targetType: 'world_entry',
        title: 'One',
        content: 'A\nb\nY',
      },
    ],
  });
  expect(restore).toHaveBeenCalledWith(
    tab,
    expect.objectContaining({ content: 'A\nb\nY', diskVersion: 'new' }),
    false,
    expect.objectContaining({
      content: saved.notes,
      metadataVersion: 'meta',
      factsVersion: 'facts-2',
    }),
  );
});

/** A citation failure leaves every choice intact for review and never retires the checkpoint. */
it('keeps world edits available when a quotation changed outside the entry', async () => {
  bridge.readWorldTab
    .mockResolvedValueOnce({
      entry: { id: 'one', project_id: 'project', name: 'One' },
      disk_version: 'new',
      metadata_version: 'meta',
      facts_version: 'facts-2',
      notes: 'a\nB\nc',
      fact_count: 1,
      citation_count: 1,
    })
    .mockRejectedValueOnce(Error('A fact quotation changed.'));
  const { restore } = openReview(true);
  fireEvent.click(await screen.findByText('Open merged draft'));
  expect(await screen.findByText(/A fact quotation changed/)).toBeVisible();
  expect(restore).not.toHaveBeenCalled();
  expect(screen.getByLabelText('Merged preview')).toHaveValue('A\nB\nC');
});
