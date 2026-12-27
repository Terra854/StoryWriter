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
  return (
    (status === 'accepted' || status === 'canon') &&
    !(fact.valid_from != null && fact.valid_to != null && fact.valid_from > fact.valid_to)
  );
}

/**
 * Performs the is World Fact Active In Year operation used by the Time aware world state
 * workflow.
 */
export function isWorldFactActiveInYear(fact: WorldEntryFactDraft, year: number): boolean {
  if (!isWorldFactAvailableForContext(fact) || (fact.valid_from == null && fact.valid_to == null))
    return false;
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
      const duplicate = facts.some((other) => other !== fact && other.id === fact.id);
      const alternatives = facts.filter(
        (other) =>
          other !== fact &&
          isWorldFactAvailableForContext(other) &&
          other.predicate.trim().toLowerCase() === fact.predicate.trim().toLowerCase() &&
          other.value !== fact.value,
      );
      const disputed = alternatives.some((other) => isWorldFactActiveInYear(other, year));
      const researchDispute = alternatives.some(
        (other) =>
          (other.valid_from ?? -Infinity) <= (fact.valid_to ?? Infinity) &&
          (fact.valid_from ?? -Infinity) <= (other.valid_to ?? Infinity),
      );
      if (!duplicate && !disputed && isWorldFactActiveInYear(fact, year))
        acc.activeFacts.push(fact);
      else acc.inactiveFacts.push(fact);
      if (!duplicate && !researchDispute && isWorldFactAvailableForContext(fact))
        acc.contextFacts.push(fact);
      return acc;
    },
    {
      activeFacts: [] as WorldEntryFactDraft[],
      inactiveFacts: [] as WorldEntryFactDraft[],
      contextFacts: [] as WorldEntryFactDraft[],
    },
  );
}
