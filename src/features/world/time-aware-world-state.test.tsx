/**
 * Tests Time aware world state behavior for the world feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app worldbuilding frontend behavior for Time Aware World State.
 */
import { expect, it } from 'vitest';

import { splitWorldFactsForYear } from './time-aware-world-state.store';

/**
 * Covers the behavior where the app splits inferred world assertions by the viewed year.
 */
it('splits inferred world assertions by the viewed year', () => {
  const result = splitWorldFactsForYear(
    [
      {
        id: 'fact_old',
        predicate: 'home',
        value: 'North Gate',
        valid_from: 1200,
        valid_to: 1240,
      },
      {
        id: 'fact_current',
        predicate: 'home',
        value: 'Citadel',
        valid_from: 1241,
        valid_to: null,
      },
      {
        id: 'fact_rejected',
        predicate: 'rumor',
        value: 'False trail',
        status: 'rejected',
      },
    ],
    1247,
  );

  expect(result.activeFacts.map((fact) => fact.id)).toEqual(['fact_current']);
  expect(result.inactiveFacts.map((fact) => fact.id)).toEqual(['fact_old', 'fact_rejected']);
  expect(result.contextFacts.map((fact) => fact.id)).toEqual(['fact_old', 'fact_current']);
});
