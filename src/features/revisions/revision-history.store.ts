/**
 * Owns client-side state transitions for Revision history. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { ProjectDocumentContent } from '../workspace/projectWorkspace.types';
import type { SelectionAiSuggestion } from '../ai/selection-ai-actions.types';
import type {
  RevisionAttributionResult,
  RevisionRecord,
  RevisionSourceCount,
  RevisionTarget,
} from './revision-history.types';

/** This local marker survives spreading during staging but cannot come from provider JSON. */
export const revisionSplice = Symbol('reviewed revision');

/** Only a local history preview may stage blank replacements or zero-width insertions. */
export type ReviewedSplice = SelectionAiSuggestion & {
  [revisionSplice]?: { before: string; after: string };
};

/**
 * Performs the revision Target From Document operation used by the Revision history workflow.
 */
export function revisionTargetFromDocument(
  activeDocument: ProjectDocumentContent | null | undefined,
  title: string,
): RevisionTarget | null {
  if (!activeDocument) return null;

  if (activeDocument.story_id === 'world-entry') {
    return {
      targetType: 'world_entry',
      storyId: null,
      documentId: null,
      entryId: activeDocument.document_id,
      title: title || activeDocument.title,
    };
  }

  return {
    targetType: 'manuscript',
    storyId: activeDocument.story_id,
    documentId: activeDocument.document_id,
    entryId: null,
    title: title || activeDocument.title,
  };
}

/**
 * Performs the revision Source Label operation used by the Revision history workflow.
 */
export function revisionSourceLabel(source: string): string {
  if (source === 'autosave') return 'Autosave';
  if (source === 'ai_assisted') return 'AI';
  if (source === 'restored') return 'restore';
  if (source === 'imported') return 'import';
  if (source === 'system') return 'system';
  return 'you';
}

/**
 * Performs the revision Source Class operation used by the Revision history workflow.
 */
export function revisionSourceClass(source: string): string {
  return source === 'ai_assisted' ? 'ai' : 'human';
}

/**
 * Performs the revision Age Label operation used by the Revision history workflow.
 */
export function revisionAgeLabel(createdAt: string, now = new Date()): string {
  const created = new Date(createdAt);
  if (Number.isNaN(created.getTime())) return createdAt;

  const elapsedSeconds = Math.max(0, Math.floor((now.getTime() - created.getTime()) / 1000));
  if (elapsedSeconds < 60) return `${elapsedSeconds}s`;
  const elapsedMinutes = Math.floor(elapsedSeconds / 60);
  if (elapsedMinutes < 60) return `${elapsedMinutes}m`;
  const elapsedHours = Math.floor(elapsedMinutes / 60);
  if (elapsedHours < 24) return `${elapsedHours}h`;
  return `${Math.floor(elapsedHours / 24)}d`;
}

/**
 * Performs the revision Preview Title operation used by the Revision history workflow.
 */
export function revisionPreviewTitle(revision: RevisionRecord | null | undefined): string {
  if (!revision) return 'Preview';
  return `${revisionSourceLabel(revision.source)} · ${revision.word_count} words`;
}

/**
 * Performs the revision Attribution From Revisions operation used by the Revision history
 * workflow.
 */
export function revisionAttributionFromRevisions(
  revisions: RevisionRecord[],
): RevisionAttributionResult {
  const counts = ['manual', 'autosave', 'ai_assisted', 'restored', 'imported', 'system'].map(
    (source) => ({
      source,
      label: revisionSourceLabel(source),
      count: revisions.filter((revision) => revision.source === source).length,
    }),
  ) satisfies RevisionSourceCount[];
  const countFor = (source: string) => counts.find((count) => count.source === source)?.count ?? 0;

  return {
    revisions,
    counts,
    manual_count: countFor('manual'),
    ai_assisted_count: countFor('ai_assisted'),
    restored_count: countFor('restored'),
    imported_count: countFor('imported'),
    system_count: countFor('system'),
    latest_source: revisions[0]?.source ?? null,
    trust_summary: revisionAttributionSummary(counts),
  };
}

/**
 * Performs the revision Attribution Summary operation used by the Revision history workflow.
 */
export function revisionAttributionSummary(counts: RevisionSourceCount[]): string {
  const active = counts
    .filter((count) => count.count > 0)
    .map((count) => `${count.count} ${count.label}`);
  return active.length === 0
    ? 'No saved revisions yet.'
    : `Revision history includes ${active.join(', ')} change(s).`;
}

/**
 * Performs the revision Preview Inline Suggestion operation used by the Revision history
 * workflow.
 */
export function revisionPreviewInlineSuggestion(
  currentContent: string,
  revisionContent: string,
  revision: Pick<RevisionRecord, 'id' | 'summary'>,
): ReviewedSplice | null {
  if (currentContent === revisionContent) return null;

  const range = changedRange(currentContent, revisionContent);
  const originalText = currentContent.slice(range.currentStart, range.currentEnd);
  const replacementText = revisionContent.slice(range.revisionStart, range.revisionEnd);

  return {
    id: `revision_preview_${revision.id}`,
    [revisionSplice]: { before: currentContent, after: revisionContent },
    workflow: 'revision_history',
    title: 'Revision preview ready',
    explanation: `Previewing ${revision.summary || 'saved revision'} inline.`,
    rangeStart: range.currentStart,
    rangeEnd: range.currentEnd,
    originalText,
    replacementText,
    hunks: [
      {
        id: `revision_preview_${revision.id}_hunk_1`,
        rangeStart: range.currentStart,
        rangeEnd: range.currentEnd,
        originalText,
        replacementText,
        status: 'pending',
      },
    ],
  };
}

/**
 * Performs the changed Range operation used by the Revision history workflow.
 */
function changedRange(currentContent: string, revisionContent: string) {
  const minLength = Math.min(currentContent.length, revisionContent.length);
  let prefixLength = 0;
  while (
    prefixLength < minLength &&
    currentContent[prefixLength] === revisionContent[prefixLength]
  ) {
    prefixLength += 1;
  }

  // Keep emoji and each CRLF intact in both the old and the new suggestion range.
  const splits = (text: string, at: number) =>
    (text[at - 1] === '\r' && text[at] === '\n') ||
    (/[\uD800-\uDBFF]/.test(text.charAt(at - 1)) && /[\uDC00-\uDFFF]/.test(text.charAt(at)));
  if (splits(currentContent, prefixLength) || splits(revisionContent, prefixLength)) prefixLength--;

  let suffixLength = 0;
  while (
    suffixLength < minLength - prefixLength &&
    currentContent[currentContent.length - 1 - suffixLength] ===
      revisionContent[revisionContent.length - 1 - suffixLength]
  ) {
    suffixLength += 1;
  }
  if (
    splits(currentContent, currentContent.length - suffixLength) ||
    splits(revisionContent, revisionContent.length - suffixLength)
  )
    suffixLength--;

  return {
    currentStart: prefixLength,
    currentEnd: currentContent.length - suffixLength,
    revisionStart: prefixLength,
    revisionEnd: revisionContent.length - suffixLength,
  };
}
