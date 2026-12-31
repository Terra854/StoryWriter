/** Review a fact's validity interval without changing the statement, links or provenance. */
import { useState } from 'react';
import { dateInputs, type DateInputs } from './fact-drafts';
import type { WorldEntryFactDraft } from './edit-world-entries.types';
import { earlier, orderedYear, readFactTiming, type FactTiming } from './chronology';

/** Use the same optional boundaries on new proposals and existing accepted facts. */
export function FactDateFields({
  fact,
  inputs,
}: {
  fact?: WorldEntryFactDraft;
  inputs?: DateInputs;
}) {
  return (
    <>
      <label className="field">
        Valid from year
        <input
          name="from"
          type="number"
          step="1"
          min="-2147483648"
          max="2147483647"
          defaultValue={inputs?.from ?? fact?.valid_from ?? ''}
        />
      </label>
      <label className="field">
        Valid from order
        <input
          name="fromOrder"
          type="number"
          step="1"
          min="0"
          max="2147483647"
          defaultValue={inputs?.fromOrder ?? fact?.valid_from_order ?? ''}
          placeholder="Unknown"
        />
      </label>
      <label className="field">
        Valid through year
        <input
          name="to"
          type="number"
          step="1"
          min="-2147483648"
          max="2147483647"
          defaultValue={inputs?.to ?? fact?.valid_to ?? ''}
        />
      </label>
      <label className="field">
        Valid through order
        <input
          name="toOrder"
          type="number"
          step="1"
          min="0"
          max="2147483647"
          defaultValue={inputs?.toOrder ?? fact?.valid_to_order ?? ''}
          placeholder="Unknown"
        />
      </label>
      <p>
        Both endpoints are included. Leave order blank when the sequence within a year is unknown.
      </p>
    </>
  );
}

/** Retain the typed draft on Back and submit the exact four fields reviewed by the author. */
export function FactTimingEditor({
  inputs,
  onEdit,
  fact,
  disabled,
  busy,
  onSave,
  onCancel,
}: {
  inputs?: DateInputs;
  onEdit: (dates: DateInputs) => void;
  fact: WorldEntryFactDraft;
  disabled: boolean;
  busy: boolean;
  onSave: (timing: FactTiming) => void;
  onCancel: () => void;
}) {
  const [review, setReview] = useState<FactTiming | null>(null);
  const [error, setError] = useState('');
  return (
    <form
      className="fact-connections"
      aria-label="Edit fact timing"
      onChange={(event) => onEdit(dateInputs(new window.FormData(event.currentTarget)))}
      onSubmit={(e) => {
        e.preventDefault();
        if (disabled) return;
        if (review) {
          onSave(review);
          return;
        }
        const timing = readFactTiming(new window.FormData(e.currentTarget));
        if (typeof timing === 'string') {
          setError(timing);
          return;
        }
        if (
          fact.story_context?.known_by?.some((k) =>
            earlier(k.learned_year, k.learned_order, timing.valid_from, timing.valid_from_order),
          )
        ) {
          setError(
            'A character learned this fact before the new start. Check the knowledge dates.',
          );
          return;
        }
        setError('');
        setReview(timing);
      }}
    >
      <div hidden={!!review} onChange={() => setError('')}>
        <FactDateFields fact={fact} inputs={inputs} />
      </div>
      {error && <p role="alert">{error}</p>}
      {review && (
        <p role="status">
          Proposed validity · {orderedYear(review.valid_from, review.valid_from_order)} to{' '}
          {orderedYear(review.valid_to, review.valid_to_order, 'unknown')}
        </p>
      )}
      <div>
        <button className="rev-act" type="submit" disabled={disabled}>
          {review ? 'Save timing' : 'Review timing'}
        </button>
        {review && (
          <button className="rev-act" type="button" disabled={busy} onClick={() => setReview(null)}>
            Back to editing
          </button>
        )}
        <button className="rev-act" type="button" disabled={busy} onClick={onCancel}>
          Cancel timing
        </button>
      </div>
    </form>
  );
}
