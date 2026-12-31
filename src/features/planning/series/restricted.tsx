/** Isolated reader view. Only publication positions, entered query and authorized words reach the DOM. */
import { useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { PlanningProps, Series } from '../types';
import { ScenePosition } from './position';
import { readerChoices, verifyReader, type ReaderRow } from './reader';

type Preview = { rows: ReaderRow[]; versions: string[] };

/** Remount on a changed source, keeping obsolete quotes out of view even for one render. */
export function RestrictedReader({
  props,
  series,
  back,
}: {
  props: PlanningProps;
  series: Series;
  back: () => void;
}) {
  const catalog = useMemo(() => readerChoices(props, series), [props, series]);
  const [cutoff, setCutoff] = useState(-1);
  const [query, setQuery] = useState('');
  const [snapshot, setSnapshot] = useState<Preview>();
  const [page, setPage] = useState(0);
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState(false);
  const generation = useRef(0);
  const clear = () => {
    generation.current++;
    setSnapshot(undefined);
    setChecking(false);
    setError(false);
    setPage(0);
  };
  useLayoutEffect(() => {
    // Returning from another window can follow an external edit. Do not reuse a previous result.
    const lifetime = generation;
    const invalidate = () => clear();
    window.addEventListener('focus', invalidate);
    return () => {
      lifetime.current++;
      window.removeEventListener('focus', invalidate);
    };
  }, []);
  const search = async () => {
    clear();
    const token = generation.current;
    const current = () => generation.current === token;
    setChecking(true);
    try {
      const result = await verifyReader(props, series, cutoff, current);
      if (current()) setSnapshot(result);
    } catch {
      if (current()) setError(true);
    } finally {
      if (current()) setChecking(false);
    }
  };
  const advise = async (row: ReaderRow) => {
    if (!snapshot || checking) return;
    const token = ++generation.current;
    const current = () => generation.current === token;
    const recheck = async () => {
      if (!current()) return false;
      try {
        const next = await verifyReader(props, series, cutoff, current);
        if (current() && JSON.stringify(next) === JSON.stringify(snapshot)) return true;
      } catch {
        /* Use one generic message. A filename or private fact must never surface here. */
      }
      if (current()) {
        // Once invalidated, the old approval callback must remain invalid after an undo.
        generation.current++;
        setChecking(false);
        setSnapshot(undefined);
        setError(true);
      }
      return false;
    };
    setChecking(true);
    try {
      if ((await recheck()) && current()) props.onAdvice(row.text, recheck);
    } finally {
      if (current()) setChecking(false);
    }
  };
  const needle = query.trim().toLowerCase();
  const matches = useMemo(
    () => snapshot?.rows.filter((r) => !needle || r.text.toLowerCase().includes(needle)) ?? [],
    [snapshot, needle],
  );
  return (
    <section aria-label="Restricted reader" className="series-panel">
      <div className="series-row">
        <h3>Reader view</h3>
        <button
          type="button"
          className="chip"
          onClick={() => {
            clear();
            back();
          }}
        >
          Back to author view
        </button>
      </div>
      <p>
        Search only the words explicitly released through the selected scene, in reading order. This
        does not search manuscript prose or change the main project search. The open editor remains
        unfiltered.
      </p>
      {catalog.blocked ? (
        <p role="alert">
          Reader view is unavailable. Save pending changes and check the series, scene links and
          coverage in author view.
        </p>
      ) : (
        <>
          <ScenePosition
            positions={catalog.positions}
            value={cutoff}
            choose={(value) => {
              clear();
              setCutoff(value);
            }}
          />
          <form
            onSubmit={(e) => {
              e.preventDefault();
              if (cutoff >= 0 && !checking) void search();
            }}
          >
            <label>
              Search released text
              <input
                type="search"
                value={query}
                maxLength={160}
                placeholder="Leave blank to show all released text"
                onChange={(e) => {
                  clear();
                  setQuery(e.target.value);
                }}
              />
            </label>
            <div className="series-row">
              <button
                className="chip on"
                type="submit"
                disabled={cutoff < 0 || checking || props.busy}
              >
                {query.trim() ? 'Search releases' : 'Show releases'}
              </button>
              {checking && (
                <button className="chip" type="button" onClick={clear}>
                  Cancel check
                </button>
              )}
            </div>
          </form>
          {checking && <p role="status">Checking the saved reading order and sources…</p>}
          {error && (
            <p role="alert">
              This view could not be verified. Return to author view, refresh the plan and check the
              sources.
            </p>
          )}
          {snapshot && (
            <>
              <p role="status">
                {matches.length} {matches.length === 1 ? 'result' : 'results'} · verified through{' '}
                {catalog.positions[cutoff]?.label}
              </p>
              <p>
                Review advice opens a separate approval step with only that release. No other text
                from this view is attached.
              </p>
              {matches.slice(page * 10, (page + 1) * 10).map((row, i) => (
                <article key={i}>
                  <strong>{row.where}</strong>
                  <blockquote>{row.text}</blockquote>
                  <button
                    type="button"
                    className="chip"
                    disabled={checking || props.busy}
                    onClick={() => void advise(row)}
                  >
                    Review advice
                  </button>
                </article>
              ))}
              {matches.length > 10 && (
                <div className="series-row">
                  <button
                    type="button"
                    className="chip"
                    disabled={!page}
                    onClick={() => setPage(page - 1)}
                  >
                    Previous results
                  </button>
                  <button
                    type="button"
                    className="chip"
                    disabled={(page + 1) * 10 >= matches.length}
                    onClick={() => setPage(page + 1)}
                  >
                    Next results
                  </button>
                </div>
              )}
            </>
          )}
        </>
      )}
    </section>
  );
}
