/** Shared author controls for timeline research and a deliberately dated scene. */
import { validOrder } from '../world/chronology';
import { TimeOrderField } from '../world/time-order-field';
import type { ScenePolicy } from './story-memory.types';

/** Only a complete, explicit year may restrict an approved request. */
function validScene(policy: ScenePolicy) {
  return (
    policy.mode === 'research' ||
    (typeof policy.cutoff === 'number' &&
      Number.isInteger(policy.cutoff) &&
      policy.cutoff >= -2147483648 &&
      policy.cutoff <= 2147483647 &&
      validOrder(policy.cutoff_order))
  );
}

/** Stage year and viewpoint together so typing a year never submits a partial cutoff. */
export function ScenePolicyFields({
  value,
  viewpoints = [],
  onChange,
  onApply,
  dirty,
}: {
  value: ScenePolicy;
  viewpoints?: Array<{ id: string; name: string }>;
  onChange: (next: ScenePolicy) => void;
  onApply: () => void;
  dirty: boolean;
}) {
  return (
    <div className="story-memory-scene">
      <label className="field">
        Evidence mode
        <select
          aria-label="Evidence mode"
          value={value.mode}
          onChange={(event) =>
            onChange({ mode: event.target.value === 'scene' ? 'scene' : 'research' })
          }
        >
          <option value="research">Author research</option>
          <option value="scene">Scene-aware</option>
        </select>
      </label>
      {value.mode === 'scene' && (
        <>
          <label className="field">
            Scene year
            <input
              type="number"
              aria-label="Scene year"
              step="1"
              value={value.cutoff ?? ''}
              onChange={(event) =>
                onChange({
                  ...value,
                  cutoff: event.target.value === '' ? null : event.target.valueAsNumber,
                })
              }
            />
          </label>
          <TimeOrderField
            value={value.cutoff_order}
            onChange={(cutoff_order) => onChange({ ...value, cutoff_order })}
            placeholder="Whole year"
          />
          <label className="field">
            Viewpoint
            <select
              aria-label="Viewpoint"
              value={value.viewpoint_id ?? ''}
              onChange={(event) => onChange({ ...value, viewpoint_id: event.target.value || null })}
            >
              <option value="">Unknown viewpoint</option>
              {viewpoints.map((point) => (
                <option key={point.id} value={point.id}>
                  {point.name}
                </option>
              ))}
            </select>
          </label>
          <p>
            {value.cutoff_order == null
              ? 'Whole year selected. Later events in that year may appear. Enter an order to limit the cutoff.'
              : 'Includes moments through this order. Missing same-year order cannot establish eligibility.'}{' '}
            Restricted facts require a matching viewpoint and recorded knowledge. Unrestricted facts
            may still be unknown to the character.
          </p>
          {!validScene(value) && (
            <p role="status">
              {!validOrder(value.cutoff_order)
                ? 'Enter a whole order from 0 to 2147483647.'
                : 'Enter a whole year for this scene.'}
            </p>
          )}
        </>
      )}
      {dirty && (
        <button className="btn-ghost" type="button" onClick={onApply} disabled={!validScene(value)}>
          {value.mode === 'scene' ? 'Apply scene' : 'Apply research mode'}
        </button>
      )}
    </div>
  );
}
