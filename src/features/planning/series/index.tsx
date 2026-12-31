/** Private series management and a separate, explicitly restricted reader workspace. */
import { useLayoutEffect, useRef, useState } from 'react';
import type { Disclosure, PlanningProps, Series } from '../types';
import { ReleaseEditor, Releases } from './release';
import { RestrictedReader } from './restricted';
import './series.css';

/** Reorder only the membership list. Never update story dates, story display order or prose. */
function Membership({
  props,
  series,
  change,
}: {
  props: PlanningProps;
  series: Series;
  change?: (next: string[]) => void;
}) {
  const { workspace } = props;
  const stories = workspace.stories.filter((s) => s.project_id === workspace.project_id);
  const remaining = stories.filter((s) => !series.story_ids.includes(s.id));
  const [pick, setPick] = useState('');
  const move = (index: number, by: number) => {
    const ids = [...series.story_ids];
    const [id] = ids.splice(index, 1);
    ids.splice(index + by, 0, id);
    change?.(ids);
  };
  return (
    <section aria-label="Reading order">
      <h4>Reading order</h4>
      <p>Book order is independent of story dates. A prequel can be read last.</p>
      <ol>
        {series.story_ids.map((id, index) => {
          const story = stories.find((s) => s.id === id);
          const used = series.disclosures.some((d) => d.at.story_id === id);
          return (
            <li key={id}>
              <div className="series-row">
                <strong>{story?.name ?? 'Missing story'}</strong>
                <small>{id}</small>
                {change && (
                  <>
                    <button
                      className="chip"
                      type="button"
                      aria-label={'Move book ' + (index + 1) + ' earlier'}
                      disabled={!index}
                      onClick={() => move(index, -1)}
                    >
                      Earlier
                    </button>
                    <button
                      className="chip"
                      type="button"
                      aria-label={'Move book ' + (index + 1) + ' later'}
                      disabled={index === series.story_ids.length - 1}
                      onClick={() => move(index, 1)}
                    >
                      Later
                    </button>
                    <button
                      className="chip"
                      type="button"
                      aria-label={'Remove book ' + (index + 1)}
                      disabled={used}
                      onClick={() => change(series.story_ids.filter((i) => i !== id))}
                    >
                      Remove
                    </button>
                  </>
                )}
              </div>
              {change && used && (
                <small>Reassign or remove this book’s releases before removing it.</small>
              )}
            </li>
          );
        })}
      </ol>
      {change && remaining.length > 0 && (
        <div className="series-row">
          <label>
            Book to add
            <select value={pick} onChange={(e) => setPick(e.target.value)}>
              <option value="">Choose a story…</option>
              {remaining.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name} · {s.id}
                </option>
              ))}
            </select>
          </label>
          <button
            type="button"
            className="chip"
            disabled={!pick || series.story_ids.length >= 500}
            onClick={() => {
              if (remaining.some((s) => s.id === pick)) change([...series.story_ids, pick]);
              setPick('');
            }}
          >
            Add book
          </button>
        </div>
      )}
      {change && !series.story_ids.length && <p>Choose at least one book.</p>}
    </section>
  );
}

/** Cross-book work remains owned by its original track and can be edited in the studio. */
function CrossingTracks({ props, series }: { props: PlanningProps; series: Series }) {
  const tracks = props.data.tracks.flatMap((track) => {
    const owners = new Set([track.story_id, ...track.story_ids]);
    const books = series.story_ids.flatMap((id, index) => (owners.has(id) ? [index + 1] : []));
    return books.length >= 2 ? [{ track, books }] : [];
  });
  const [visible, setVisible] = useState(20);
  return (
    <section aria-label="Cross-book work">
      <h4>Across books · {tracks.length}</h4>
      {!tracks.length && (
        <p>
          Choose additional stories in the planning studio to follow a shared arc, plot or thread
          here.
        </p>
      )}
      {tracks.slice(0, visible).map(({ track, books }) => (
        <article key={track.id}>
          <strong>{track.title}</strong>
          <p>
            {track.kind} · Books {books.join(', ')} · {track.state.replace(/_/g, ' ')}
          </p>
          <button type="button" className="chip" onClick={() => props.onOpenPlan(track.id)}>
            Open plan
          </button>
        </article>
      ))}
      {visible < tracks.length && (
        <button type="button" className="chip" onClick={() => setVisible(visible + 20)}>
          More plans
        </button>
      )}
    </section>
  );
}

/** Keep the author's draft after a failed save. A refreshed baseline cannot inherit that consent. */
function SeriesDraft({
  props,
  initial,
  done,
}: {
  props: PlanningProps;
  initial: Series;
  done: (id?: string) => void;
}) {
  const [draft, setDraft] = useState(initial);
  const editingGuard = useRef(props.onEditing);
  useLayoutEffect(() => {
    editingGuard.current = props.onEditing;
  });
  useLayoutEffect(() => {
    editingGuard.current?.(true);
    return () => editingGuard.current?.(false);
  }, []);
  const [baseline] = useState({ version: props.version, boards: props.boards });
  const [editing, setEditing] = useState<Disclosure | 'new'>();
  const [review, setReview] = useState(false);
  const [failed, setFailed] = useState(false);
  const [pending, setPending] = useState(false);
  const stale = baseline.version !== props.version || props.boards !== baseline.boards;
  const { data } = props;
  const total = data.series.reduce(
    (n, s) => (s.id === draft.id ? n : n + s.disclosures.length),
    draft.disclosures.length,
  );
  const valid =
    !!draft.title.trim() &&
    draft.title.length <= 200 &&
    draft.story_ids.length >= 1 &&
    draft.story_ids.length <= 500 &&
    total <= 10000;
  const save = async () => {
    if (!valid || !review || stale || pending || props.busy) return;
    setFailed(false);
    setPending(true);
    try {
      const row = { ...draft, title: draft.title.trim() };
      const series = data.series.some((s) => s.id === row.id)
        ? data.series.map((s) => (s.id === row.id ? row : s))
        : [...data.series, row];
      if (await props.save({ ...data, series })) done(row.id);
      else setFailed(true);
    } catch {
      setFailed(true);
    } finally {
      setPending(false);
    }
  };
  return (
    <section className="series-panel" aria-label="Series draft">
      <h3>{review ? 'Review series' : 'Series draft'}</h3>
      {stale && (
        <p role="alert">
          The saved plan or board changed. Copy any new wording before canceling this draft and
          opening the latest version.
        </p>
      )}
      {failed && <p role="alert">Series was not saved. Your draft is still here.</p>}
      {editing ? (
        <ReleaseEditor
          props={props}
          series={draft}
          original={editing === 'new' ? undefined : editing}
          cancel={() => setEditing(undefined)}
          apply={(release) => {
            const disclosures =
              editing === 'new'
                ? [...draft.disclosures, release]
                : draft.disclosures.map((old) => (old.id === release.id ? release : old));
            setDraft({ ...draft, disclosures });
            setEditing(undefined);
          }}
        />
      ) : (
        <>
          {review ? (
            <>
              <strong>{draft.title}</strong>
              <p>
                Check every release against the reading order below. Moving a book can change when a
                reader may see a release. Only this private series will change.
              </p>
            </>
          ) : (
            <label>
              Series title
              <input
                value={draft.title}
                maxLength={200}
                onChange={(e) => setDraft({ ...draft, title: e.target.value })}
              />
            </label>
          )}
          <Membership
            props={props}
            series={draft}
            change={review ? undefined : (story_ids) => setDraft({ ...draft, story_ids })}
          />
          {!review && (
            <button
              type="button"
              className="chip"
              disabled={!draft.story_ids.length || total >= 10000}
              onClick={() => setEditing('new')}
            >
              Add release
            </button>
          )}
          <Releases
            props={props}
            series={draft}
            edit={review ? undefined : setEditing}
            remove={
              review
                ? undefined
                : (row) =>
                    setDraft({
                      ...draft,
                      disclosures: draft.disclosures.filter((d) => d.id !== row.id),
                    })
            }
          />
          <div className="series-row">
            {review ? (
              <>
                <button
                  type="button"
                  className="chip on"
                  disabled={!valid || stale || props.busy || pending}
                  onClick={() => void save()}
                >
                  Save series
                </button>
                <button
                  type="button"
                  className="chip"
                  disabled={pending}
                  onClick={() => setReview(false)}
                >
                  Back to editing
                </button>
              </>
            ) : (
              <button
                type="button"
                className="chip on"
                disabled={!valid || stale || props.busy}
                onClick={() => setReview(true)}
              >
                Review series
              </button>
            )}
            <button type="button" className="chip" disabled={pending} onClick={() => done()}>
              Cancel series draft
            </button>
          </div>
        </>
      )}
    </section>
  );
}

/** The host must be able to remove story titles even when the reader view closes on unmount. */
function ReaderSession({
  props,
  series,
  back,
}: {
  props: PlanningProps;
  series: Series;
  back: () => void;
}) {
  const callback = useRef(props.onReaderMode);
  useLayoutEffect(() => {
    callback.current = props.onReaderMode;
  });
  useLayoutEffect(() => {
    callback.current?.(true);
    return () => callback.current?.(false);
  }, []);
  // Version/order changes invalidate an already chosen cutoff and its pending AI recheck.
  const [owner] = useState({
    boards: props.boards,
    version: props.version,
    series,
    tabs: props.tabs,
  });
  if (
    owner.version !== props.version ||
    owner.boards !== props.boards ||
    owner.series !== series ||
    owner.tabs !== props.tabs
  )
    return (
      <section className="series-panel">
        <p role="alert">
          The saved plan, board or open drafts changed. Choose the reader position again.
        </p>
        <button type="button" className="chip" onClick={back}>
          Back to author view
        </button>
      </section>
    );
  return <RestrictedReader props={props} series={series} back={back} />;
}

/** Reset private editor state on a project or active story switch. */
export function SeriesPlanner(props: PlanningProps) {
  const { workspace, storyId } = props;
  return (
    <SeriesWorkspace
      key={JSON.stringify([
        workspace.project_id,
        workspace.root_path,
        workspace.resolved_root,
        storyId,
      ])}
      {...props}
    />
  );
}

/** Reader mode replaces the author interface, including every private title, note and track. */
function SeriesWorkspace(props: PlanningProps) {
  const { data, busy, storyId } = props;
  const [selected, setSelected] = useState(
    data.series.find((s) => s.story_ids.includes(storyId))?.id ?? '',
  );
  const current = data.series.find((s) => s.id === selected) ?? data.series[0];
  const [draft, setDraft] = useState<Series>();
  const [reader, setReader] = useState<Series>();
  const [deleting, setDeleting] = useState<Series>();
  const [pending, setPending] = useState(false);
  const [failed, setFailed] = useState(false);
  if (reader)
    return (
      <ReaderSession props={props} series={current ?? reader} back={() => setReader(undefined)} />
    );
  if (draft)
    return (
      <SeriesDraft
        props={props}
        initial={draft}
        done={(id) => {
          if (id) setSelected(id);
          setDraft(undefined);
        }}
      />
    );
  const remove = async () => {
    if (!current || deleting !== current || busy || pending) return;
    setPending(true);
    try {
      if (await props.save({ ...data, series: data.series.filter((s) => s.id !== current.id) })) {
        setSelected('');
        setDeleting(undefined);
      } else setFailed(true);
    } catch {
      setFailed(true);
    } finally {
      setPending(false);
    }
  };
  return (
    <section className="series-panel" aria-label="Series planning">
      <div className="series-row">
        <h3>Series</h3>
        <button
          type="button"
          className="chip"
          disabled={busy || pending || data.series.length >= 100}
          onClick={() => {
            setDeleting(undefined);
            setDraft({
              id: globalThis.crypto.randomUUID(),
              title: '',
              story_ids: [storyId],
              disclosures: [],
            });
          }}
        >
          New series
        </button>
      </div>
      {!current ? (
        <p>
          Group stories from this project in reading order. Your manuscripts and story dates stay
          unchanged.
        </p>
      ) : (
        <>
          <label>
            Selected series
            <select
              value={current.id}
              disabled={pending}
              onChange={(e) => {
                setSelected(e.target.value);
                setDeleting(undefined);
                setFailed(false);
              }}
            >
              {data.series.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.title}
                </option>
              ))}
            </select>
          </label>
          {deleting === current ? (
            <div className="series-box">
              <p>
                Remove {current.title} and its {current.disclosures.length} release records?
                Stories, manuscripts, world facts and shared plans stay intact.
              </p>
              {failed && (
                <p role="alert">Could not delete this series. Check the saved plan and retry.</p>
              )}
              <div className="series-row">
                <button
                  type="button"
                  className="chip"
                  disabled={busy || pending}
                  onClick={() => void remove()}
                >
                  Confirm delete series
                </button>
                <button
                  type="button"
                  className="chip"
                  disabled={pending}
                  onClick={() => setDeleting(undefined)}
                >
                  Cancel deletion
                </button>
              </div>
            </div>
          ) : (
            <div className="series-row">
              <button
                type="button"
                className="chip on"
                disabled={busy || pending}
                onClick={() => setDraft(current)}
              >
                Edit series
              </button>
              <button
                type="button"
                className="chip"
                disabled={busy || pending}
                onClick={() => setReader(current)}
              >
                Reader view
              </button>
              <button
                type="button"
                className="chip"
                disabled={busy || pending}
                onClick={() => {
                  setFailed(false);
                  setDeleting(current);
                }}
              >
                Delete series
              </button>
            </div>
          )}
          <Membership props={props} series={current} />
          <CrossingTracks key={'tracks-' + current.id} props={props} series={current} />
          <Releases key={'releases-' + current.id} props={props} series={current} />
        </>
      )}
    </section>
  );
}
