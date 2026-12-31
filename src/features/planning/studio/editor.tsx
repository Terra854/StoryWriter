/** Stage private overview, plot, arc, promise and structure changes until an explicit save. */
import { useMemo, useState } from 'react';
import { ownedSceneReferences } from '../../editor/scene-time';
import type { Beat, Overview, PlanningProps, Track } from '../types';
import { Connections } from './connections';
import {
  kinds,
  newBeat,
  overviewFields,
  parentOptions,
  referencedBy,
  states,
  templates,
  type Catalog,
} from './model';

/** Optional templates contribute only explicitly selected independent beats to this draft. */
function TemplatePicker({ append }: { append: (beats: Beat[]) => void }) {
  const [choice, setChoice] = useState<keyof typeof templates | ''>('');
  const [custom, setCustom] = useState('');
  const [skip, setSkip] = useState<number[]>([]);
  const rows =
    choice === 'custom'
      ? custom
          .split('\n')
          .map((v) => v.trim())
          .filter(Boolean)
      : choice
        ? templates[choice].names
        : [];
  const use = rows.filter((_, i) => !skip.includes(i));
  const invalid = rows.length > 100 || use.some((name) => name.length > 200);
  return (
    <fieldset>
      <legend>Optional structure</legend>
      <label>
        Beat template
        <select
          value={choice}
          onChange={(e) => {
            setChoice(e.target.value as typeof choice);
            setSkip([]);
          }}
        >
          <option value="">Start with individual beats</option>
          {Object.entries(templates).map(([id, value]) => (
            <option key={id} value={id}>
              {value.label}
            </option>
          ))}
        </select>
      </label>
      {choice === 'custom' && (
        <label>
          One beat per line
          <textarea
            rows={4}
            maxLength={16000}
            value={custom}
            onChange={(e) => {
              setCustom(e.target.value);
              setSkip([]);
            }}
          />
        </label>
      )}
      {choice && (
        <>
          <p>Choose steps to copy. Existing beats and linked scenes stay in place.</p>
          {rows.slice(0, 100).map((name, index) => (
            <label key={index} className="studio-check">
              <input
                type="checkbox"
                checked={!skip.includes(index)}
                onChange={() =>
                  setSkip(skip.includes(index) ? skip.filter((i) => i !== index) : [...skip, index])
                }
              />
              {name}
            </label>
          ))}
          {invalid && <p role="alert">Use up to 100 lines with up to 200 characters each.</p>}
          <div className="studio-line">
            <button
              type="button"
              disabled={!use.length || invalid}
              onClick={() => {
                append(use.map((value) => newBeat(value)));
                setChoice('');
                setSkip([]);
              }}
            >
              Add selected beats
            </button>
          </div>
        </>
      )}
    </fieldset>
  );
}

/** Pause on a changed snapshot. A later refresh must never rebase private edits silently. */
function Actions({
  kind,
  valid,
  changed,
  cancel,
}: {
  kind: string;
  valid: boolean;
  changed: boolean;
  cancel: () => void;
}) {
  return (
    <>
      {changed && (
        <p role="alert">
          The saved plan changed. Keep a copy of your edits and reopen the current plan.
        </p>
      )}
      <div className="studio-line studio-actions">
        <button type="submit" className="btn primary" disabled={!valid || changed}>
          Save {kind}
        </button>
        <button type="button" onClick={cancel}>
          Cancel
        </button>
      </div>
    </>
  );
}

/** Save only the active story's private overview. Others retain their exact storage values. */
export function OverviewEditor({
  props,
  value,
  cancel,
  done,
}: {
  props: PlanningProps;
  value: Overview;
  cancel: () => void;
  done: () => void;
}) {
  const [draft, set] = useState(value);
  const [version] = useState(props.version);
  const changed = version !== props.version;
  const valid = (Object.keys(overviewFields) as (keyof typeof overviewFields)[]).some((k) =>
    draft[k].trim(),
  );
  return (
    <form
      onSubmit={async (e) => {
        e.preventDefault();
        if (changed || props.busy || !valid) return;
        const overviews = props.data.overviews.filter((o) => o.story_id !== draft.story_id);
        if (await props.save({ ...props.data, overviews: [...overviews, draft] })) done();
      }}
    >
      <fieldset disabled={props.busy}>
        <legend>Edit story overview</legend>
        {(Object.keys(overviewFields) as (keyof typeof overviewFields)[]).map((k) => (
          <label key={k}>
            {overviewFields[k]}
            <textarea
              autoFocus={k === 'conflict'}
              value={draft[k]}
              rows={3}
              maxLength={16000}
              onChange={(e) => set({ ...draft, [k]: e.target.value })}
            />
          </label>
        ))}
        <Actions {...{ valid, changed, cancel }} kind="overview" />
      </fieldset>
    </form>
  );
}

/** Adding a story enables its scene references. Unlink those scenes before removing it. */
function Books({
  track,
  props,
  change,
}: {
  track: Track;
  props: PlanningProps;
  change: (value: Track) => void;
}) {
  const linked = new Set(track.beats.flatMap((b) => b.scenes.map((s) => s.story_id)));
  return (
    <details>
      <summary>Additional books · {track.story_ids.length}</summary>
      <p>Include another book to link its scenes. Remove those links before removing the book.</p>
      {props.workspace.stories
        .filter((s) => s.project_id === props.workspace.project_id && s.id !== track.story_id)
        .map((s) => {
          const checked = track.story_ids.includes(s.id);
          return (
            <label className="studio-check" key={s.id}>
              <input
                type="checkbox"
                checked={checked}
                disabled={checked ? linked.has(s.id) : track.story_ids.length >= 500}
                onChange={() =>
                  change({
                    ...track,
                    story_ids: checked
                      ? track.story_ids.filter((id) => id !== s.id)
                      : [...track.story_ids, s.id],
                  })
                }
              />
              {s.name}
            </label>
          );
        })}
    </details>
  );
}

/** Order controls affect the beat list only. Cross-links follow stable IDs in the current draft. */
export function TrackEditor({
  value,
  props,
  catalog,
  cancel,
  done,
}: {
  value: Track;
  props: PlanningProps;
  catalog: Catalog;
  cancel: () => void;
  done: (id: string) => void;
}) {
  const [track, set] = useState(value);
  const [version] = useState(props.version);
  const [selected, select] = useState(value.beats[0]?.id);
  const [remove, setRemove] = useState<string | null>(null);
  const index = track.beats.findIndex((b) => b.id === selected);
  const offset = Math.max(0, Math.floor(index / 80) * 80);
  const beat = track.beats[index];
  const { data, workspace } = props;
  const changed = version !== props.version;
  const valid = !!track.title.trim() && track.beats.every((b) => b.title.trim());
  const linkedBy = beat && referencedBy(data.tracks, track, beat);
  const entries = ownedSceneReferences(workspace.world_entries, workspace.project_id);
  const parents = useMemo(
    () => parentOptions(data.tracks, track.id, track.story_id),
    [data.tracks, track.id, track.story_id],
  );
  /** Template copies and single beats are inserted into the draft only. */
  function append(beats: Beat[]) {
    set({ ...track, beats: [...track.beats, ...beats] });
    select(beats[0].id);
    setRemove(null);
  }
  /** Replace just the selected beat without mutating its saved counterpart. */
  function update(next: Beat) {
    set({ ...track, beats: track.beats.map((b) => (b.id === next.id ? next : b)) });
  }
  /** Reordering never changes beat IDs, prose order or prerequisite links. */
  function move(offset: -1 | 1) {
    const beats = [...track.beats];
    beats.splice(index, 1);
    beats.splice(index + offset, 0, beat);
    set({ ...track, beats });
  }
  return (
    <form
      onSubmit={async (e) => {
        e.preventDefault();
        if (changed || props.busy || !valid) return;
        const tracks = data.tracks.some((t) => t.id === track.id)
          ? data.tracks.map((t) => (t.id === track.id ? track : t))
          : [...data.tracks, track];
        if (await props.save({ ...data, tracks })) done(track.id);
      }}
    >
      <fieldset disabled={props.busy}>
        <legend>
          {data.tracks.some((t) => t.id === track.id) ? 'Edit' : 'New'} {track.kind}
        </legend>
        <label>
          {kinds[track.kind]} title
          <input
            autoFocus
            value={track.title}
            required
            maxLength={200}
            onChange={(e) => set({ ...track, title: e.target.value })}
          />
        </label>
        <label>
          Purpose
          <textarea
            rows={3}
            maxLength={16000}
            value={track.intent}
            onChange={(e) => set({ ...track, intent: e.target.value })}
          />
        </label>
        <label>
          State
          <select
            value={track.state}
            onChange={(e) => set({ ...track, state: e.target.value as Track['state'] })}
          >
            {Object.entries(states).map(([id, label]) => (
              <option key={id} value={id}>
                {label}
              </option>
            ))}
          </select>
        </label>
        {track.kind === 'plot' && (
          <label>
            Parent plot
            <select
              value={track.parent_id ?? ''}
              onChange={(e) => set({ ...track, parent_id: e.target.value || null })}
            >
              <option value="">Independent plot</option>
              {parents.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.title}
                </option>
              ))}
            </select>
          </label>
        )}
        {track.kind === 'arc' && (
          <label>
            Character or group
            <select
              value={track.character_id ?? ''}
              onChange={(e) => set({ ...track, character_id: e.target.value || null })}
            >
              <option value="">Unassigned</option>
              {track.character_id && !entries.some((e) => e.id === track.character_id) && (
                <option value={track.character_id}>Missing entry ({track.character_id})</option>
              )}
              {entries.map((e) => (
                <option key={e.id} value={e.id}>
                  {e.name} · {e.id}
                </option>
              ))}
            </select>
          </label>
        )}
        <Books {...{ track, props }} change={set} />
        {track.kind === 'framework' && <TemplatePicker append={append} />}
        <div className="studio-line">
          <strong>Beats · {track.beats.length}</strong>
          <button type="button" onClick={() => append([newBeat()])}>
            Add beat
          </button>
        </div>
        {beat && (
          <>
            <label>
              Selected beat
              <select
                value={selected}
                onChange={(e) => {
                  select(e.target.value);
                  setRemove(null);
                }}
              >
                {track.beats.slice(offset, offset + 80).map((b, i) => (
                  <option key={b.id} value={b.id}>
                    {offset + i + 1}. {b.title || 'Untitled beat'}
                  </option>
                ))}
              </select>
            </label>
            {track.beats.length > 80 && (
              <div className="studio-line">
                <button
                  type="button"
                  disabled={offset === 0}
                  onClick={() => {
                    select(track.beats[offset - 80].id);
                    setRemove(null);
                  }}
                >
                  Previous beats
                </button>
                <button
                  type="button"
                  disabled={offset + 80 >= track.beats.length}
                  onClick={() => {
                    select(track.beats[offset + 80].id);
                    setRemove(null);
                  }}
                >
                  Next beats
                </button>
              </div>
            )}
            <label>
              Beat title
              <input
                required
                maxLength={200}
                value={beat.title}
                onChange={(e) => update({ ...beat, title: e.target.value })}
              />
            </label>
            <label>
              Role
              <input
                maxLength={200}
                value={beat.role}
                placeholder={
                  track.kind === 'thread'
                    ? 'Setup, clue or payoff'
                    : 'Decision, setback or turning point'
                }
                onChange={(e) => update({ ...beat, role: e.target.value })}
              />
            </label>
            <label>
              Evidence
              <select
                value={beat.state}
                onChange={(e) => update({ ...beat, state: e.target.value as Beat['state'] })}
              >
                <option value="planned">Planned</option>
                <option value="observed">Observed in the manuscript</option>
              </select>
            </label>
            <label>
              Beat notes
              <textarea
                rows={3}
                maxLength={16000}
                value={beat.notes}
                onChange={(e) => update({ ...beat, notes: e.target.value })}
              />
            </label>
            <div className="studio-line">
              <button type="button" disabled={index === 0} onClick={() => move(-1)}>
                Move earlier
              </button>
              <button
                type="button"
                disabled={index === track.beats.length - 1}
                onClick={() => move(1)}
              >
                Move later
              </button>
              <button type="button" disabled={!!linkedBy} onClick={() => setRemove(beat.id)}>
                Remove beat
              </button>
            </div>
            {linkedBy && (
              <small>
                Before removing this beat, unlink it from {linkedBy.title || 'this draft'}.
              </small>
            )}
            {remove === beat.id && !linkedBy && (
              <div className="studio-line">
                Remove this beat and its links? Scenes will stay in place.
                <button
                  type="button"
                  onClick={() => {
                    const beats = track.beats.filter((b) => b.id !== beat.id);
                    set({ ...track, beats });
                    select(beats[Math.min(index, beats.length - 1)]?.id);
                    setRemove(null);
                  }}
                >
                  Confirm removal
                </button>
                <button type="button" onClick={() => setRemove(null)}>
                  Keep beat
                </button>
              </div>
            )}
            <Connections key={beat.id} {...{ track, beat, props, catalog, update }} />
          </>
        )}
        {track.beats.some((b) => !b.title.trim()) && (
          <p role="status">Give every beat a title before saving.</p>
        )}
        <Actions {...{ valid, changed, cancel }} kind={track.kind} />
      </fieldset>
    </form>
  );
}
