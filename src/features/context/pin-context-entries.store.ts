/**
 * Owns client-side state transitions for Pin context entries. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import type { PinContextCandidate } from './pin-context-entries.types';

/**
 * Performs the world Entry To Pinned Context Candidate operation used by the Pin context
 * entries workflow.
 */
export function worldEntryToPinnedContextCandidate(
  entry: WorkspaceWorldEntry,
): PinContextCandidate {
  return {
    item_type: 'world_entry',
    id: entry.id,
    title: entry.name,
    content: entry.summary,
    reason: 'Pinned by user',
    priority: 0,
    source: 'pinned',
    inclusion: 'guaranteed',
  };
}

/**
 * Performs the build Pinned Context Candidates operation used by the Pin context entries
 * workflow.
 */
export function buildPinnedContextCandidates(
  entries: WorkspaceWorldEntry[],
): PinContextCandidate[] {
  return entries
    .filter((entry) => entry.pinned)
    .map(worldEntryToPinnedContextCandidate)
    .sort((left, right) => left.title.localeCompare(right.title));
}

/**
 * Performs the merge Pinned And Automatic Context Candidates operation used by the Pin context
 * entries workflow.
 */
export function mergePinnedAndAutomaticContextCandidates(
  entries: WorkspaceWorldEntry[],
  automaticCandidates: PinContextCandidate[],
): PinContextCandidate[] {
  const pinnedCandidates = buildPinnedContextCandidates(entries);
  const pinnedIds = new Set(pinnedCandidates.map((candidate) => candidate.id));
  return [
    ...pinnedCandidates,
    ...automaticCandidates.filter((candidate) => !pinnedIds.has(candidate.id)),
  ];
}

/**
 * Performs the pinned Entry Count operation used by the Pin context entries workflow.
 */
export function pinnedEntryCount(entries: WorkspaceWorldEntry[]): number {
  return entries.filter((entry) => entry.pinned).length;
}
