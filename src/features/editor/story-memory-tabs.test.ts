/** Regression tests for preserving source bindings without acknowledging concurrent typing. */
import { expect, it } from 'vitest';
import {
  acknowledgeWorldMemory,
  createOpenDocumentTab,
  markOpenDocumentTabSaved,
  updateOpenDocumentTab,
} from './multiple-document-tabs.store';

it('preserves link metadata for each story and updates the baseline without dropping newer text', () => {
  const link = {
    id: 'one',
    entry_id: 'silver',
    document_id: 'opening',
    range_start: 0,
    range_end: 4,
    text: 'Luna',
  };
  const input = {
    storyId: 'A',
    documentId: 'opening',
    title: 'Opening',
    content: 'Luna',
    entityLinks: [link],
  };
  const original = createOpenDocumentTab(input);
  const other = createOpenDocumentTab({ ...input, storyId: 'B', entityLinks: [] });
  expect(original.entityLinks).toEqual([link]);
  const typing = updateOpenDocumentTab([original, other], original.id, { content: 'Luna speaks' });
  const [updated, sibling] = markOpenDocumentTabSaved(
    typing,
    { ...input, entityLinks: [], diskVersion: 'v2' },
    original,
  );
  expect(updated).toMatchObject({
    entityLinks: [],
    content: 'Luna speaks',
    dirty: true,
    diskVersion: 'v2',
  });
  expect(sibling).toEqual(other);
});

it('advances a world metadata baseline without losing a concurrent submission or its attribution', () => {
  const input = {
    kind: 'worldEntry' as const,
    entryId: 'one',
    title: 'One',
    content: 'Notes',
    diskVersion: 'v1',
  };
  const original = createOpenDocumentTab(input);
  const [changed] = updateOpenDocumentTab([original], original.id, {
    content: 'Rewritten',
    revisionSource: 'ai_assisted',
    revisionSummary: 'Reviewed',
  });
  const saving = {
    ...changed,
    saving: true,
    submittedGeneration: changed.generation,
    pendingClose: true,
  };
  const world = { ...input, diskVersion: 'v2', content: 'Restored' };
  expect(acknowledgeWorldMemory(saving, world, 'v1')).toMatchObject({
    diskVersion: 'v2',
    savedContent: 'Restored',
    content: 'Rewritten',
    dirty: true,
    saving: true,
    pendingClose: true,
    submittedGeneration: changed.generation,
    revisionSource: 'ai_assisted',
    revisionSummary: 'Reviewed',
  });
  expect(acknowledgeWorldMemory(original, world, 'v1')).toMatchObject({
    dirty: false,
    content: 'Restored',
    reloadEpoch: 1,
    historyUndoDepth: 0,
    savedUndoDepth: 0,
  });
  expect(
    acknowledgeWorldMemory(original, { ...input, diskVersion: 'v2' }, 'v1').reloadEpoch,
  ).toBeUndefined();
  expect(acknowledgeWorldMemory(original, world, 'outdated')).toBe(original);
});
