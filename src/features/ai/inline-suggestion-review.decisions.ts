/** Split only independently applicable changes. All returned ranges use raw UTF-16. */
import type { InlineSuggestionReviewSuggestion as Proposal } from './inline-suggestion-review.types';
import { inspectReplacements, type JoinedReplacement } from './replacement-joins';

type Hunk = Proposal['hunks'][number];

/** A single audit can prove several locations against the same manuscript version.
 * Applying one first would invalidate that proof. Touching ranges also share a join. */
export function decisionGroups(suggestion: Proposal) {
  const groups: Hunk[][] = [];
  for (const hunk of suggestion.hunks) {
    const last = groups[groups.length - 1];
    if (
      last &&
      (suggestion.auditIssues?.length || last[last.length - 1].rangeEnd === hunk.rangeStart)
    ) {
      last.push(hunk);
    } else groups.push([hunk]);
  }
  return groups;
}

/** Pin the visible group membership beside every decorated range. A stale control
 * never silently falls back to a bulk decision when an ID disappears. */
export function decisionGroup(suggestion: Proposal, hunkId?: string) {
  if (hunkId === undefined) return suggestion.hunks;
  return decisionGroups(suggestion).find((group) => group.some((hunk) => hunk.id === hunkId)) ?? [];
}

/** A change can be safe in the proposed final text but unsafe next to a pending
 * original. Capture both joins so accepting one part never relies on the bulk preview. */
export function reviewJoins(content: string, suggestion: Proposal) {
  const combined = inspectReplacements(content, suggestion);
  const groups = decisionGroups(suggestion);
  if (groups.length < 2) return combined;
  const individual = groups.flatMap((hunks) =>
    inspectReplacements(content, { ...suggestion, hunks }),
  );
  return combined.map((join, index) => ({ ...join, individual: individual[index] }));
}

/** Recheck both visible edges and any repeated phrase detected farther away. */
export function sameJoin(first: JoinedReplacement, second: JoinedReplacement): boolean {
  return (
    first.id === second.id &&
    first.before === second.before &&
    first.after === second.after &&
    first.replacement === second.replacement &&
    first.warnings.length === second.warnings.length &&
    first.warnings.every((message, index) => message === second.warnings[index]) &&
    (first.individual && second.individual
      ? sameJoin(first.individual, second.individual)
      : !first.individual && !second.individual)
  );
}

/** Rebuild top-level fields as well as hunk coordinates. In particular a remainder
 * of one must still pass the single-hunk consistency guard on its next review. */
export function subset(suggestion: Proposal, hunks: Hunk[]): Proposal {
  return {
    ...suggestion,
    hunks,
    rangeStart: hunks[0].rangeStart,
    rangeEnd: hunks[hunks.length - 1].rangeEnd,
    originalText: hunks.map((h) => h.originalText).join('\n\n'),
    replacementText: hunks.map((h) => h.replacementText).join('\n\n'),
  };
}

/** Original target text never relocates implicitly after a partial decision. Shift
 * only later ranges by the actual accepted text length, including CRLF and emoji. */
export function remainingProposal(suggestion: Proposal, decided: Hunk[], accepted: boolean) {
  const ids = new Set(decided.map((h) => h.id));
  let shift = 0;
  const remaining: Hunk[] = [];
  for (const hunk of suggestion.hunks) {
    if (ids.has(hunk.id)) {
      if (accepted) shift += hunk.replacementText.length - hunk.originalText.length;
    } else {
      remaining.push({
        ...hunk,
        rangeStart: hunk.rangeStart + shift,
        rangeEnd: hunk.rangeEnd + shift,
      });
    }
  }
  return remaining.length ? subset(suggestion, remaining) : null;
}
