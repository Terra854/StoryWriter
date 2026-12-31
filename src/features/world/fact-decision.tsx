/** An authority decision is tied to one rendered fact and the exact reviewed entry version. */
import { useState } from 'react';
import { orderedYear } from './chronology';
import type { WorldEntryFactDraft } from './edit-world-entries.types';
import { conflictingFacts } from './fact-authority';

/** Preserve the familiar single-click proposal workflow when there is no possible conflict.
 * Withdrawal and acceptance of a competing claim always require an explicit second step. */
export function FactDecision({
  fact,
  facts,
  disabled,
  decide,
}: {
  fact: WorldEntryFactDraft;
  facts: WorldEntryFactDraft[];
  disabled: boolean;
  decide: (action: 'accept' | 'reject' | 'withdraw') => void;
}) {
  const [review, setReview] = useState(false);
  const proposed = fact.status === 'proposed';
  if (!review)
    return proposed ? (
      <div>
        <button
          type="button"
          className="rev-act"
          disabled={disabled}
          aria-label={'Accept ' + fact.predicate}
          onClick={() =>
            conflictingFacts(fact, facts).length ? setReview(true) : decide('accept')
          }
        >
          Accept
        </button>
        <button
          type="button"
          className="rev-act"
          disabled={disabled}
          aria-label={'Reject ' + fact.predicate}
          onClick={() => decide('reject')}
        >
          Reject
        </button>
      </div>
    ) : (
      <button
        type="button"
        className="rev-act"
        disabled={disabled}
        aria-label={'Withdraw ' + fact.predicate}
        onClick={() => setReview(true)}
      >
        Withdraw fact
      </button>
    );
  const conflicts = conflictingFacts(fact, facts);
  return (
    <div role="group" aria-label="Review fact decision">
      {proposed ? (
        <p role="alert">
          Accepting “{fact.value}” could dispute the following claims. Conflicting facts are
          excluded from evidence while the disagreement remains.
        </p>
      ) : (
        <p>
          Withdraw “{fact.value}” from approved evidence? This keeps the claim, its source and
          revision history. Check any facts that depend on it.
        </p>
      )}
      {conflicts.length > 0 && (
        <>
          {!proposed && <p>Overlapping claims may become eligible again.</p>}
          <ul>
            {conflicts.map((other, index) => (
              <li key={index}>
                {other.value} · {other.source || 'Unknown source'} ·{' '}
                {orderedYear(other.valid_from, other.valid_from_order)} to{' '}
                {orderedYear(other.valid_to, other.valid_to_order, 'unknown')}
              </li>
            ))}
          </ul>
        </>
      )}
      <button type="button" className="rev-act" onClick={() => setReview(false)}>
        Cancel decision
      </button>
      <button
        type="button"
        className="rev-act"
        disabled={disabled}
        onClick={() => decide(proposed ? 'accept' : 'withdraw')}
      >
        {proposed ? 'Accept conflicting fact' : 'Confirm withdrawal'}
      </button>
    </div>
  );
}
