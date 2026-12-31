/** Private story intent, plot lines, character changes and explicit promise tracking. */
import { type ComponentRef, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { ownedSceneReferences } from '../../editor/scene-time';
import type { PlanningProps, Track } from '../types';
import { SceneLinks } from './connections';
import { OverviewEditor, TrackEditor } from './editor';
import {
  kinds,
  newTrack,
  overviewFields,
  referencedBy,
  sceneCatalog,
  states,
  type Catalog,
} from './model';
import './studio.css';

/** Scope drafts to a project and book. Losing a validated focus hint during an edit
 * must never unmount the author's form. Explicit navigation is guarded by the shell. */
export function Studio(props: PlanningProps) {
  return (
    <StoryStudio
      key={JSON.stringify([
        props.workspace.project_id,
        props.workspace.resolved_root,
        props.storyId,
      ])}
      {...props}
    />
  );
}

/** Follow shared references directly. Only saved decisions can become reviewed revision tasks. */
function TrackDetails({
  track,
  props,
  catalog,
  follow,
}: {
  track: Track;
  props: PlanningProps;
  catalog: Catalog;
  follow: (id: string) => void;
}) {
  const selectedBeat = props.position?.trackId === track.id ? props.position.beatId : undefined;
  const [page, setPage] = useState(() => Math.max(0, Math.floor(track.beats.findIndex(b=>b.id===selectedBeat) / 25)));
  const destination = useRef<HTMLElement>(null);
  // Restore focus once, never after ordinary rerenders or while editing another field.
  useLayoutEffect(() => { destination.current?.focus(); }, [selectedBeat]);
  const tracks = props.data.tracks;
  const parent = tracks.find((t) => t.id === track.parent_id);
  const entry = ownedSceneReferences(
    props.workspace.world_entries,
    props.workspace.project_id,
  ).find((e) => e.id === track.character_id);
  const names = new Map(props.workspace.stories.map((s) => [s.id, s.name]));
  const references = new Map(tracks.flatMap((t) => t.beats.map((b) => [b.id, { t, b }] as const)));
  const start = page * 25;
  const active = track.beats.slice(start, start + 25);
  const books = [track.story_id, ...track.story_ids];
  const incomplete = books.filter((id) => !catalog.all[id] || catalog.all[id].omissions.length);
  return (
    <>
      <div className="studio-line">
        <strong>{states[track.state]}</strong>
        <span>
          {kinds[track.kind]} · {books.map((id) => names.get(id) ?? 'Missing story').join(', ')}
        </span>
      </div>
      {track.intent && <p className="studio-text">{track.intent}</p>}
      {track.kind === 'arc' && (
        <div className="studio-line">
          Character or group
          {entry ? (
            <button type="button" onClick={() => props.onOpenEntry(entry.id)}>
              {entry.name}
            </button>
          ) : track.character_id ? (
            'Missing world entry'
          ) : (
            'Unassigned'
          )}
        </div>
      )}
      {parent && (
        <div className="studio-line">
          Subplot of{' '}
          <button type="button" onClick={() => follow(parent.id)}>
            {parent.title}
          </button>
        </div>
      )}
      <div className="studio-line">
        <button type="button" disabled={props.busy} onClick={() => props.onTask(track)}>
          Create revision task
        </button>
        <span>
          {track.beats.length} {track.beats.length === 1 ? 'beat' : 'beats'}
        </span>
      </div>
      {incomplete.length > 0 && (
        <p role="status">
          Incomplete scene coverage in {incomplete.map((id) => names.get(id) ?? id).join(', ')}.
          Check Storyboard before repairing links.
        </p>
      )}
      {active.map((beat, index) => (
        <article key={beat.id} tabIndex={beat.id === selectedBeat ? -1 : undefined}
          ref={beat.id === selectedBeat ? destination : undefined}>
          <h4>
            {start + index + 1}. {beat.title}
          </h4>
          <small>
            {beat.state === 'planned' ? 'Planned' : 'Observed'}
            {beat.role && ` · ${beat.role}`}
          </small>
          {beat.notes && <p className="studio-text">{beat.notes}</p>}
          {!beat.scenes.length ? (
            <p>No scenes linked.</p>
          ) : (
            <SceneLinks {...{ beat, props, catalog }} trackId={track.id} />
          )}
          {(['requires', 'related'] as const).map((kind) =>
            beat[kind].map((id) => {
              const ref = references.get(id);
              return (
                <div className="studio-line" key={kind + id}>
                  <span>{kind === 'requires' ? 'Requires' : 'Related to'}</span>
                  {ref ? (
                    <button type="button" onClick={() => follow(ref.t.id)}>
                      {ref.t.title} · {ref.b.title}
                    </button>
                  ) : (
                    'Missing beat'
                  )}
                </div>
              );
            }),
          )}
          <div className="studio-line">
            <button type="button" disabled={props.busy} onClick={() => props.onTask(track, beat)}>
              Create task for beat
            </button>
          </div>
        </article>
      ))}
      {track.beats.length > 25 && (
        <div className="studio-line">
          <button type="button" disabled={page === 0} onClick={() => setPage(page - 1)}>
            Previous beats
          </button>
          <span>
            {start + 1}–{start + active.length} of {track.beats.length}
          </span>
          <button
            type="button"
            disabled={start + active.length >= track.beats.length}
            onClick={() => setPage(page + 1)}
          >
            Next beats
          </button>
        </div>
      )}
    </>
  );
}

/** Keep edits separate from selection and render a bounded set of records at a time. */
function StoryStudio(props: PlanningProps) {
  const { workspace, storyId, data, board, boards, tabs } = props;
  const story = workspace.stories.find(
    (s) => s.id === storyId && s.project_id === workspace.project_id,
  );
  const [id, select] = useState(props.focusId ?? '');
  const heading = useRef<ComponentRef<'h3'>>(null);
  // A whole-track task has no beat. Its heading is the keyboard destination.
  useLayoutEffect(() => {
    if (props.focusId && !props.position?.beatId) heading.current?.focus();
  }, [props.focusId, props.position?.beatId]);
  const [draft, edit] = useState<Track | 'overview' | null>(null);
  const editing = draft !== null;
  const { onEditing } = props;
  // Register before paint so a native close cannot race the first visible edit.
  useLayoutEffect(() => {
    if (!editing) return;
    onEditing?.(true);
    return () => onEditing?.(false);
  }, [editing, onEditing]);
  const [deleting, setDeleting] = useState<string | null>(null);
  const [filter, setFilter] = useState('');
  const [page, setPage] = useState(0);
  const [message, setMessage] = useState('');
  const catalog = useMemo(
    () => sceneCatalog({ boards, board, storyId, tabs }),
    [boards, board, storyId, tabs],
  );
  const tracks = data.tracks.filter((t) => t.story_id === storyId || t.story_ids.includes(storyId));
  const found = tracks.filter((t) =>
    [t.title, kinds[t.kind], states[t.state]].some((v) =>
      v.toLowerCase().includes(filter.trim().toLowerCase()),
    ),
  );
  const start = Math.min(page, Math.max(0, Math.ceil(found.length / 25) - 1)) * 25;
  const current = tracks.find((t) => t.id === id);
  const overview = data.overviews.find((o) => o.story_id === storyId);
  const locked = props.busy || !!draft;
  const subject = current?.kind ?? 'overview';
  const dependent = current && referencedBy(data.tracks, current);
  const showingDelete = deleting === props.version;
  /** An explicit cancellation or confirmed save releases the draft and pending decisions. */
  function show(next: string, text = '') {
    select(next);
    edit(null);
    setDeleting(null);
    setMessage(text);
  }
  /** Start from the existing immutable record or a newly allocated private track. */
  function begin(value: Track | 'overview') {
    edit(value);
    setMessage('');
    setDeleting(null);
  }
  /** Never apply a previous deletion confirmation to a newly refreshed snapshot. */
  async function remove() {
    if (!showingDelete || dependent || props.busy) return;
    const next = current
      ? { ...data, tracks: data.tracks.filter((t) => t.id !== current.id) }
      : { ...data, overviews: data.overviews.filter((o) => o.story_id !== storyId) };
    if (await props.save(next))
      show('', 'Removed from this plan. Manuscript scenes are unchanged.');
  }
  return (
    <section aria-label="Story studio" className="plan-studio">
      <aside aria-label="Private plans">
        <button
          type="button"
          disabled={locked}
          aria-pressed={!current && !draft}
          onClick={() => show('')}
        >
          Story overview
        </button>
        <div className="studio-tools">
          {(Object.keys(kinds) as Track['kind'][]).map((kind) => (
            <button
              type="button"
              key={kind}
              disabled={locked}
              onClick={() => begin(newTrack(storyId, kind))}
            >
              New {kind}
            </button>
          ))}
        </div>
        {tracks.length > 0 && (
          <>
            <label>
              Find a plan
              <input
                type="search"
                value={filter}
                onChange={(e) => {
                  setFilter(e.target.value);
                  setPage(0);
                }}
              />
            </label>
            <small>
              {found.length} of {tracks.length} {tracks.length === 1 ? 'plan' : 'plans'}
            </small>
            {found.slice(start, start + 25).map((t) => (
              <div key={t.id} className="studio-item">
                <button
                  type="button"
                  disabled={locked}
                  aria-pressed={t.id === id}
                  onClick={() => show(t.id)}
                >
                  {t.title}
                </button>
                <small>
                  {kinds[t.kind]} · {states[t.state]}
                </small>
              </div>
            ))}
            {found.length > 25 && (
              <div className="studio-line">
                <button
                  type="button"
                  disabled={start === 0}
                  onClick={() => setPage(start / 25 - 1)}
                >
                  Previous plans
                </button>
                <button
                  type="button"
                  disabled={start + 25 >= found.length}
                  onClick={() => setPage(start / 25 + 1)}
                >
                  Next plans
                </button>
              </div>
            )}
          </>
        )}
      </aside>
      <div className="studio-detail">
        <small>Private planning · {story?.name}</small>
        {message && <p role="status">{message}</p>}
        {draft === 'overview' ? (
          <OverviewEditor
            props={props}
            value={
              overview ?? {
                story_id: storyId,
                conflict: '',
                stakes: '',
                themes: '',
                ending: '',
                alternatives: '',
              }
            }
            cancel={() => show(id)}
            done={() => show('', 'Overview saved.')}
          />
        ) : draft ? (
          <TrackEditor
            value={draft}
            {...{ props, catalog }}
            cancel={() => show(id)}
            done={(next) => show(next, 'Plan saved.')}
          />
        ) : (
          <>
            <h3 ref={current ? heading : undefined} tabIndex={current ? -1 : undefined}>
              {current?.title ?? 'Story overview'}
            </h3>
            <div className="studio-line">
              <button
                type="button"
                disabled={props.busy}
                onClick={() => begin(current ?? 'overview')}
              >
                Edit {subject}
              </button>
              {(current || overview) && (
                <button
                  type="button"
                  disabled={props.busy || !!dependent}
                  onClick={() => setDeleting(props.version)}
                >
                  Delete {subject}
                </button>
              )}
            </div>
            {dependent && (
              <p>Before deleting this plan, remove its connections from {dependent.title}.</p>
            )}
            {showingDelete && (
              <div className="studio-line" role="group" aria-label="Confirm deletion">
                <span>
                  Remove this {subject} and its private links? Manuscript scenes and tasks will
                  remain.
                </span>
                <button type="button" disabled={props.busy} onClick={() => void remove()}>
                  Confirm deletion
                </button>
                <button type="button" disabled={props.busy} onClick={() => setDeleting(null)}>
                  Keep {subject}
                </button>
              </div>
            )}
            {current ? (
              <TrackDetails
                key={current.id + props.version}
                track={current}
                follow={(next) =>
                  tracks.some((t) => t.id === next) ? show(next) : props.onOpenPlan(next)
                }
                {...{ props, catalog }}
              />
            ) : (
              <>
                <p>
                  Plans describe intent. They never change the manuscript or establish world facts.
                </p>
                <article>
                  <h4>Working premise</h4>
                  <p className="studio-text">
                    {story?.logline || 'Add a premise in story details.'}
                  </p>
                </article>
                {overview &&
                  (Object.keys(overviewFields) as (keyof typeof overviewFields)[]).map(
                    (k) =>
                      overview[k] && (
                        <article key={k}>
                          <h4>{overviewFields[k]}</h4>
                          <p className="studio-text">{overview[k]}</p>
                        </article>
                      ),
                  )}
              </>
            )}
          </>
        )}
      </div>
    </section>
  );
}
