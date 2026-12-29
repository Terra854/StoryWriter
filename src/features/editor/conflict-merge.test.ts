/** Validate the exact manuscript text proposed when local and external edits diverge. */
import { expect, it } from 'vitest';
import {
  buildMergePlan,
  previewConflictMerge,
  recoveryAncestor,
  resolveMerge,
} from './conflict-merge';
import { createOpenDocumentTab, updateOpenDocumentTab } from './multiple-document-tabs.store';

/** Construct a versioned manuscript pair with one shared, trusted baseline. */
function versions(base: string, local: string, external: string) {
  const saved = createOpenDocumentTab({
    storyId: 'story',
    documentId: 'chapter',
    title: 'Chapter',
    content: base,
    diskVersion: 'original',
  });
  return {
    draft: { ...saved, dirty: true, content: local },
    disk: { ...saved, content: external, diskVersion: 'external' },
  };
}

/** Respect both directions, including deletion and deliberate trailing whitespace. */
it.each([
  ['a\r\nb\nc', '🦀  \r\nb\nc', 'a\r\nb\nlast  ', '🦀  \r\nb\nlast  '],
  ['a\nb', 'a\nend', 'start\nb', 'start\nend'],
  ['a\rb\rc', 'a\rb\r', 'x\ra\rb\rc', 'x\ra\rb\r'],
  ['a\nb\n', 'a\n', 'first\nb\n', 'first\n'],
  ['a\nb\n', 'a\nb\nlast\n', 'first\nb\n', 'first\nb\nlast\n'],
])(
  'preserves the original separators when combining changes to %j',
  (base, local, external, result) => {
    const { draft, disk } = versions(base, local, external);
    expect(previewConflictMerge(draft, disk)).toBe(result);
  },
);

/** Overlapping changes and ambiguous anchors require explicit review. */
it.each([
  ['a\nb', 'a\nleft', 'a\nright'],
  ['a\nb', 'a\nnew\nb', 'a\nother\nb'],
  ['a\nb', 'a\nnew\nb', 'a\nother'],
  ['a\nb\nb\n', 'a\nb\n', 'other\nb\nb\n'],
  ['a\nb', 'a\nb', 'a\nother'],
  ['a\nb', 'a\nlocal', 'a\nb'],
])('withholds ambiguous or incomplete merges for %j', (base, local, external) => {
  const { draft, disk } = versions(base, local, external);
  expect(previewConflictMerge(draft, disk)).toBeNull();
});

/** The text algorithm must never be asked to guess about owners or anchored metadata. */
it('limits the preview to unlinked manuscripts with unchanged titles and verified versions', () => {
  const { draft, disk } = versions('a\nb', 'a\nend', 'start\nb');
  const links = [
    {
      id: 'link',
      document_id: 'chapter',
      entry_id: 'entry',
      range_start: 0,
      range_end: 1,
      text: 'a',
    },
  ];
  for (const change of [
    { kind: 'worldEntry' as const },
    { title: 'Renamed' },
    { entityLinks: links },
    { diskVersion: null },
    { saving: true },
    { pendingClose: true },
  ]) {
    expect(previewConflictMerge({ ...draft, ...change }, disk)).toBeNull();
  }
  for (const change of [
    { id: 'another:chapter' },
    { title: 'Renamed' },
    { entityLinks: links },
    { diskVersion: null },
    { diskVersion: draft.diskVersion },
  ]) {
    expect(previewConflictMerge(draft, { ...disk, ...change })).toBeNull();
  }
});

/** The two sides can interleave many times, without normalizing any line terminator. */
it.each([
  ['a\nb\nc', 'changed\nb\nchanged', 'a\nother\nc', 'changed\nother\nchanged'],
  ['1\r2\n3\r\n4\n5', 'α\r2\nγ\r\n4\nω', '1\rβ\n3\r\nδ\n5', 'α\rβ\nγ\r\nδ\nω'],
])('retains each independent edit against %j', (base, local, external, result) => {
  const { draft, disk } = versions(base, local, external);
  expect(previewConflictMerge(draft, disk)).toBe(result);
});

/** A tie is never resolved by presentation order, including repeated lines and deletions. */
it.each([
  ['a\nb\nb\n', 'a\nb\n', 'other\nb\nb\n', 'other\nb\n', 'other\nb\nb\n'],
  ['a\nb', 'a\nnew\nb', 'a\nother\nb', 'a\nnew\nb', 'a\nother\nb'],
  ['a\nb', 'a\nnew\nb', 'a\nother', 'a\nnew\nb', 'a\nother'],
])('requires an explicit version for an ambiguous region of %j', (base, local, external, a, b) => {
  const { draft, disk } = versions(base, local, external);
  const plan = buildMergePlan(draft, disk)!;
  expect(resolveMerge(plan, [])).toBeNull();
  expect(resolveMerge(plan, ['draft'])?.content).toBe(a);
  expect(resolveMerge(plan, ['saved'])?.content).toBe(b);
});

/** An author may choose different sides for independent conflicts in one comparison. */
it('retains unrelated edits when resolving two overlaps', () => {
  const { draft, disk } = versions('a\nb\nc\nd\ne\nf', 'A\nb\nC\nd\nE\nf', 'X\nb\nY\nd\ne\nF');
  const plan = buildMergePlan(draft, disk)!;
  expect(resolveMerge(plan, ['draft'])).toBeNull();
  expect(resolveMerge(plan, ['draft', 'saved'])?.content).toBe('A\nb\nY\nd\nE\nF');
});

/** A sidecar-only change can safely advance the world tab's guard while preserving prose. */
it('reviews world notes and title separately from metadata and facts', () => {
  const { draft, disk } = versions('a\nb\nc', 'A\nb\nC', 'a\nB\nc');
  const world = {
    ...draft,
    kind: 'worldEntry' as const,
    entryId: 'e',
    metadataVersion: 'm',
    factsVersion: 'f',
  };
  const saved = { ...disk, metadataVersion: 'new', factsVersion: 'new', title: 'Renamed' };
  expect(resolveMerge(buildMergePlan(world, saved)!, [])).toEqual({
    title: 'Renamed',
    content: 'A\nB\nC',
  });
  expect(previewConflictMerge(world, { ...saved, content: world.savedContent })).toBe(
    world.content,
  );
  expect(buildMergePlan(world, { ...saved, factsVersion: undefined })).toBeNull();
  const plan = buildMergePlan({ ...world, title: 'My title' }, saved)!;
  expect(resolveMerge(plan, [])).toBeNull();
  expect(resolveMerge(plan, ['draft'])?.title).toBe('My title');
});

/** Recovery must keep the original ancestor across a changed-on-disk reopen and checkpoint. */
it('does not substitute a newly loaded body as an old draft’s common ancestor', () => {
  const { draft, disk } = versions('a\nb\nc', 'A\nb\nC', 'a\nB\nc');
  const reopened = { ...disk, savedContent: disk.content };
  const legacy = recoveryAncestor(reopened, { ...draft, baselineVersion: null });
  expect(legacy.baselineVersion).toBeNull();
  expect(buildMergePlan({ ...draft, ...legacy }, disk)).toBeNull();
  const verified = recoveryAncestor(reopened, { ...draft, baselineVersion: draft.diskVersion });
  expect(verified.savedContent).toBe(disk.content);
  expect(verified.mergeAncestor?.content).toBe('a\nb\nc');
  expect(previewConflictMerge({ ...draft, ...verified }, disk)).toBe('A\nB\nC');
});

/** Avoid constructing a pathological comparison on the editor thread. */
it('declines a comparison beyond the bounded line budget', () => {
  const { draft, disk } = versions('x\n'.repeat(50001), 'X', 'Y');
  expect(buildMergePlan(draft, disk)).toBeNull();
});

/** Returning to v1's title cannot retire a recovery checkpoint while v2 is on disk. */
it('compares recovered work to the latest disk body across another checkpoint', () => {
  const { draft, disk } = versions('old prose', 'old prose', 'newer on disk');
  const opened = { ...disk, savedContent: disk.content };
  const record = { ...draft, title: 'New title', baselineVersion: draft.diskVersion };
  const adopted = { ...record, ...recoveryAncestor(opened, record) };
  const [reverted] = updateOpenDocumentTab([adopted], adopted.id, { title: draft.savedTitle });
  expect(reverted.dirty).toBe(true);
  expect(reverted.savedContent).toBe('newer on disk');
  expect(reverted.mergeAncestor?.content).toBe('old prose');
  const [clean] = updateOpenDocumentTab([reverted], reverted.id, { content: opened.content });
  expect(clean.dirty).toBe(false);
  expect(clean.diskVersion).toBe(opened.diskVersion);
  expect(clean.mergeAncestor).toBeUndefined();
});
