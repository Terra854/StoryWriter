/**
 * Owns client-side state transitions for Time aware world state. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { WorldEntryFactDraft } from './edit-world-entries.types';

/**
 * Performs the is World Fact Available For Context operation used by the Time aware world
 * state workflow.
 */
export function isWorldFactAvailableForContext(fact: WorldEntryFactDraft): boolean {
  const status = (fact.status || 'accepted').trim().toLowerCase();
  return status !== 'rejected' && status !== 'deprecated';
}

/**
 * Performs the is World Fact Active In Year operation used by the Time aware world state
 * workflow.
 */
export function isWorldFactActiveInYear(fact: WorldEntryFactDraft, year: number): boolean {
  if (!isWorldFactAvailableForContext(fact)) return false;
  const startsBeforeOrAt = fact.valid_from == null || year >= fact.valid_from;
  const endsAfterOrAt = fact.valid_to == null || year <= fact.valid_to;
  return startsBeforeOrAt && endsAfterOrAt;
}

/**
 * Performs the split World Facts For Year operation used by the Time aware world state
 * workflow.
 */
export function splitWorldFactsForYear(facts: WorldEntryFactDraft[], year: number) {
  return facts.reduce(
    (acc, fact) => {
      if (isWorldFactActiveInYear(fact, year)) acc.activeFacts.push(fact);
      else acc.inactiveFacts.push(fact);
      if (isWorldFactAvailableForContext(fact)) acc.contextFacts.push(fact);
      return acc;
    },
    {
      activeFacts: [] as WorldEntryFactDraft[],
      inactiveFacts: [] as WorldEntryFactDraft[],
      contextFacts: [] as WorldEntryFactDraft[],
    },
  );
}
