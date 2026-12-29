/** Edit private planning fields independently of prose and optional model context. */
import { useState } from 'react';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { ownedSceneReferences, sceneYear, type SceneDate } from './scene-time';

/** A reference can outlive a deleted world entry or timeline event. */
export interface ScenePlan extends SceneDate {
  title?: string;
  notes?: string;
  status?: string;
  pov?: string | null;
  location?: string | null;
  participants?: string[];
}

/** Unresolved plans retain their last quote until the author chooses a new owner. */
export interface SceneRecord {
  id: string;
  index: number | null;
  prefix: string;
  plan: ScenePlan;
}

/** Submit a typed proposal without writing until the author confirms the preview. */
export function ScenePlanForm({
  workspace,
  plan,
  onReview,
  onCancel,
  busy,
}: {
  workspace: ProjectWorkspace;
  plan: ScenePlan;
  onReview: (value: ScenePlan) => void;
  onCancel: () => void;
  busy: boolean;
}) {
  const [draft, set] = useState<ScenePlan>(() => ({
    title: plan.title ?? '',
    status: plan.status ?? 'Draft',
    notes: plan.notes ?? '',
    pov: plan.pov ?? null,
    location: plan.location ?? null,
    participants: plan.participants ?? [],
    year: plan.year ?? null,
    event: plan.event ?? null,
    offset: plan.offset ?? 0,
  }));
  const entries = ownedSceneReferences(workspace.world_entries, workspace.project_id);
  const events = ownedSceneReferences(workspace.timeline_events, workspace.project_id);
  const linked = [draft.pov, draft.location, ...(draft.participants ?? [])].filter(
    (v): v is string => !!v,
  );
  const missing = [...new Set(linked.filter((id) => !entries.some((e) => e.id === id)))];
  const options = (
    <>
      {missing.map((id) => (
        <option key={id} value={id}>
          Missing entry ({id})
        </option>
      ))}
      {entries.map((e) => (
        <option key={e.id} value={e.id}>
          {e.name} · {e.id}
        </option>
      ))}
    </>
  );
  const year = sceneYear(draft, events);
  return (
    <form
      className="scene-form"
      onSubmit={(event) => {
        event.preventDefault();
        onReview(draft);
      }}
    >
      <h3>Scene details</h3>
      <label>
        Scene title
        <input value={draft.title} onChange={(e) => set({ ...draft, title: e.target.value })} />
      </label>
      <label>
        Status
        <input value={draft.status} onChange={(e) => set({ ...draft, status: e.target.value })} />
      </label>
      <label>
        Viewpoint
        <select
          value={draft.pov ?? ''}
          onChange={(e) => set({ ...draft, pov: e.target.value || null })}
        >
          <option value="">Unknown</option>
          {options}
        </select>
      </label>
      <label>
        Location
        <select
          value={draft.location ?? ''}
          onChange={(e) => set({ ...draft, location: e.target.value || null })}
        >
          <option value="">Unknown</option>
          {options}
        </select>
      </label>
      <label className="scene-wide">
        Participants
        <select
          multiple
          value={draft.participants}
          onChange={(e) =>
            set({ ...draft, participants: Array.from(e.target.selectedOptions, (v) => v.value) })
          }
        >
          {options}
        </select>
      </label>
      <label>
        Date based on
        <select
          value={draft.event ?? ''}
          onChange={(e) => set({ ...draft, event: e.target.value || null, year: null, offset: 0 })}
        >
          <option value="">Year or unknown</option>
          {draft.event && !events.some((e) => e.id === draft.event) && (
            <option value={draft.event}>Missing event</option>
          )}
          {events.map((e) => (
            <option key={e.id} value={e.id}>
              {e.title} · {e.id}
            </option>
          ))}
        </select>
      </label>
      {draft.event ? (
        <label>
          Years from event
          <input
            type="number"
            required
            value={draft.offset ?? 0}
            onChange={(e) => set({ ...draft, offset: e.target.valueAsNumber })}
          />
        </label>
      ) : (
        <label>
          Scene year
          <input
            type="number"
            min={-2147483648}
            max={2147483647}
            value={draft.year ?? ''}
            onChange={(e) =>
              set({ ...draft, year: e.target.value === '' ? null : e.target.valueAsNumber })
            }
          />
        </label>
      )}
      {draft.event && (
        <p className="scene-wide">
          {year === null ? 'Date unresolved. No cutoff will be inferred.' : 'Scene year ' + year}
        </p>
      )}
      <label className="scene-wide">
        Private synopsis
        <textarea
          rows={3}
          value={draft.notes}
          onChange={(e) => set({ ...draft, notes: e.target.value })}
        />
      </label>
      <div className="scene-wide scene-actions">
        <button className="btn-ghost" type="button" disabled={busy} onClick={onCancel}>
          Cancel
        </button>
        <button className="btn-primary" disabled={busy}>
          Review details
        </button>
      </div>
    </form>
  );
}
