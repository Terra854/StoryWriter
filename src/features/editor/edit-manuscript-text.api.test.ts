/** Protect reviewed native save guards and keep sibling drafts out of checkpoint payloads. */
import { expect, it, vi } from 'vitest';

import { invokeCommand } from '../../shared/api/tauriClient';

import { recoverEditorDraft, saveManuscriptText } from './edit-manuscript-text.api';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

it('binds the requested chapter to the opened project, physical folder and disk version', async () => {
  vi.mocked(invokeCommand).mockResolvedValueOnce({ active_document: { content: 'edited' } });
  await saveManuscriptText('/link', {
    projectId: 'owner',
    resolvedRoot: '/original',
    diskVersion: 'before',
    storyId: 'story',
    documentId: 'chapter',
    content: 'edited',
  });
  expect(invokeCommand).toHaveBeenLastCalledWith('edit_manuscript_text', {
    guard: {
      expected_project_id: 'owner',
      expected_root: '/original',
      expected_disk_version: 'before',
    },
    request: expect.objectContaining({
      project_path: '/link',
      story_id: 'story',
      document_id: 'chapter',
      content: 'edited',
    }),
  });
});

it('sends the saved ancestor without serializing recovery warnings or sibling sessions', async () => {
  const checkpoint = {
    id: 'chapter',
    title: 'new',
    content: 'edited',
    diskVersion: 'current',
    savedTitle: 'old',
    savedContent: 'ancestor',
    baselineVersion: 'before',
    metadataVersion: 'metadata',
    factsVersion: 'facts',
  };
  await recoverEditorDraft('/original', 'write', {
    ...checkpoint,
    recoveryWarning: 'damaged sibling',
    others: [{ ...checkpoint, content: 'private sibling' }],
  });
  const args = vi.mocked(invokeCommand).mock.lastCall?.[1];
  expect(args?.draft).toMatchObject(checkpoint);
  expect(args?.draft).not.toHaveProperty('others');
  expect(args?.draft).not.toHaveProperty('recoveryWarning');
});
