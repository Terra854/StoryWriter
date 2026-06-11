/**
 * Tests Revision history behavior for the revisions feature. The cases describe the expected
 * contract for future changes to preserve.
 */
import { describe, expect, it } from 'vitest';

import {
  revisionAgeLabel,
  revisionAttributionFromRevisions,
  revisionPreviewInlineSuggestion,
  revisionPreviewTitle,
  revisionSourceClass,
  revisionSourceLabel,
  revisionTargetFromDocument,
} from './revision-history.store';
import type { RevisionRecord } from './revision-history.types';

/**
 * Groups revision-history store tests around target resolution, labels, attribution, and diff
 * preview conversion.
 */
describe('revision history store', () => {
  /**
   * Covers the behavior where the app builds a manuscript target from an active document.
   */
  it('builds a manuscript target from an active document', () => {
    expect(
      revisionTargetFromDocument(
        {
          story_id: 'story-main',
          document_id: 'chapter-1',
          title: 'Chapter 1',
          content: '',
          word_count: 0,
          scene_count: 0,
          last_saved_at: null,
        },
        'Live title',
      ),
    ).toEqual({
      targetType: 'manuscript',
      storyId: 'story-main',
      documentId: 'chapter-1',
      entryId: null,
      title: 'Live title',
    });
  });

  it('builds a world-entry target from an opened world document', () => {
    expect(
      revisionTargetFromDocument(
        {
          story_id: 'world-entry',
          document_id: 'entry_yuzuki',
          title: 'Yuzuki',
          content: '',
          word_count: 0,
          scene_count: 0,
          last_saved_at: null,
        },
        '',
      ),
    ).toEqual({
      targetType: 'world_entry',
      storyId: null,
      documentId: null,
      entryId: 'entry_yuzuki',
      title: 'Yuzuki',
    });
  });

  it('labels revision sources', () => {
    const revision: RevisionRecord = {
      id: 'rev_1',
      target_type: 'manuscript',
      target_id: 'story-main/chapter-1',
      title: 'Chapter 1',
      source: 'ai_assisted',
      summary: 'Accepted edit',
      snapshot_path: 'revisions/patches/rev_1.md',
      word_count: 42,
      created_at: '2026-05-24T00:00:00Z',
    };

    expect(revisionSourceLabel(revision.source)).toBe('AI');
    expect(revisionSourceClass(revision.source)).toBe('ai');
    expect(revisionPreviewTitle(revision)).toBe('AI · 42 words');
  });

  it('summarizes revision attribution across manual and AI sources', () => {
    const revisions: RevisionRecord[] = [
      {
        id: 'rev_ai',
        target_type: 'manuscript',
        target_id: 'story-main/chapter-1',
        title: 'Chapter 1',
        source: 'ai_assisted',
        summary: 'Accepted AI edit',
        snapshot_path: 'revisions/patches/rev_ai.md',
        word_count: 42,
        created_at: '2026-05-24T00:01:00Z',
      },
      {
        id: 'rev_manual',
        target_type: 'manuscript',
        target_id: 'story-main/chapter-1',
        title: 'Chapter 1',
        source: 'manual',
        summary: 'Saved manuscript document',
        snapshot_path: 'revisions/patches/rev_manual.md',
        word_count: 40,
        created_at: '2026-05-24T00:00:00Z',
      },
    ];

    const attribution = revisionAttributionFromRevisions(revisions);

    expect(attribution.manual_count).toBe(1);
    expect(attribution.ai_assisted_count).toBe(1);
    expect(attribution.latest_source).toBe('ai_assisted');
    expect(attribution.trust_summary).toContain('1 AI');
  });

  it('formats relative revision age labels', () => {
    expect(revisionAgeLabel('2026-05-24T00:00:00Z', new Date('2026-05-24T00:03:00Z'))).toBe('3m');
  });

  it('builds a compact inline diff suggestion from revision content', () => {
    const revision: RevisionRecord = {
      id: 'rev_1',
      target_type: 'manuscript',
      target_id: 'story-main/chapter-1',
      title: 'Chapter 1',
      source: 'manual',
      summary: 'Saved manuscript document',
      snapshot_path: 'revisions/patches/rev_1.md',
      word_count: 4,
      created_at: '2026-05-24T00:00:00Z',
    };

    const suggestion = revisionPreviewInlineSuggestion(
      'The bell rang quickly.',
      'The bell rang slowly.',
      revision,
    );

    expect(suggestion).toMatchObject({
      workflow: 'revision_history',
      originalText: 'quick',
      replacementText: 'slow',
      rangeStart: 14,
      rangeEnd: 19,
    });
  });
});
