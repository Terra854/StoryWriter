/**
 * Covers the Revision history workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { RevisionHistoryView } from '../../src/features/revisions/revision-history';
import { renderApp } from './renderApp';

/**
 * Stores the revision Api value used by the Revision history workflow.
 */
const revisionApi = vi.hoisted(() => ({
  listRevisions: vi.fn(),
  previewRevision: vi.fn(),
  summarizeRevisionAttribution: vi.fn(),
}));

vi.mock('../../src/features/revisions/revision-history.api', () => revisionApi);

/**
 * Stores the revision value used by the Revision history workflow.
 */
const revision = {
  id: 'rev_1',
  target_type: 'manuscript',
  target_id: 'story-main/chapter-1',
  story_id: 'story-main',
  document_id: 'chapter-1',
  entry_id: null,
  title: 'Chapter 1',
  source: 'manual',
  summary: 'Saved manuscript document',
  patch_path: null,
  snapshot_path: 'revisions/patches/rev_1.md',
  word_count: 3,
  created_at: '2026-05-24T00:00:00Z',
};

/**
 * Covers the behavior where the app loads revisions and forwards preview as an inline diff request.
 */
it('loads revisions and forwards preview as an inline diff request', async () => {
  revisionApi.listRevisions.mockResolvedValue({ revisions: [revision] });
  revisionApi.summarizeRevisionAttribution.mockResolvedValue({
    target_type: 'manuscript',
    target_id: 'story-main/chapter-1',
    total_revisions: 1,
    counts: [{ source: 'manual', label: 'Manual', count: 1 }],
    latest_source: 'manual',
    trust_summary: 'Manual edits only',
  });
  revisionApi.previewRevision.mockResolvedValue({
    preview_token: 'checked',
    revision,
    content: 'First saved version.',
  });
  const onPreviewRevisionDiff = vi.fn().mockReturnValue(true);

  renderApp(
    <RevisionHistoryView
      owner={{ project_id: 'uuid', resolved_root: '/tmp/revision-project' }}
      projectPath="/tmp/revision-project"
      target={{
        targetType: 'manuscript',
        storyId: 'story-main',
        documentId: 'chapter-1',
        entryId: null,
        title: 'Chapter 1',
      }}
      dirty={false}
      currentContent="Second saved version."
      onPreviewRevisionDiff={onPreviewRevisionDiff}
    />,
  );

  expect(await screen.findByText('Saved manuscript document')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Preview' }));
  await waitFor(() => {
    expect(onPreviewRevisionDiff).toHaveBeenCalledWith(
      { revision, content: 'First saved version.', preview_token: 'checked' },
      'Second saved version.',
    );
  });
  expect(screen.queryByRole('button', { name: 'Restore' })).not.toBeInTheDocument();
});
