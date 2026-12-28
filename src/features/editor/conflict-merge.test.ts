/** Validate the exact manuscript text proposed when local and external edits diverge. */
import { expect, it } from 'vitest';
import { previewConflictMerge } from './conflict-merge';
import { createOpenDocumentTab } from './multiple-document-tabs.store';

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

/** Ranges spanning multiple independent changes must never silently drop an interior edit. */
it.each([
  ['a\nb', 'a\nleft', 'a\nright'],
  ['a\nb\nc', 'changed\nb\nchanged', 'a\nother\nc'],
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
