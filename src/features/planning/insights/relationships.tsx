/** One bounded page of directed, dated world facts. Every drawn edge has a keyboard-accessible source. */
import { useId, useRef, useState } from 'react';
import { invokeCommand } from '../../../shared/api/tauriClient';
import { orderedYear, validOrder } from '../../world/chronology';
import { ownedSceneReferences } from '../../editor/scene-time';
import type { EvidenceAnchor } from '../../search/story-memory.types';
import type { PlanningProps } from '../types';
import { planningOwner } from '../library';

/** A relationship inherits its dates and authority from this exact local fact. */
interface Edge {
  anchor: EvidenceAnchor;
  target_id: string;
  target: string | null;
  label: string;
  status: string;
  classification: string;
  reason: string;
  from: number | null;
  from_order: number | null;
  to: number | null;
  to_order: number | null;
}

/** Scope totals count inspected entries. No counts of withheld facts or unseen links are needed. */
interface History {
  checked: number;
  total: number;
  invalid: boolean;
  truncated: boolean;
  rows: Edge[];
}

const pageSize = 6;

/** Group shared endpoints independently on the two sides. Arrow labels follow list order.
 * The adjacent ordered list supplies full text, validity, conflict reasons and source controls. */
function Graph({ rows, start }: { rows: Edge[]; start: number }) {
  const marker = useId().replace(/[^a-zA-Z0-9_-]/g, '');
  const left = new Map(rows.map((row) => [row.anchor.source.document_id, row.anchor.title]));
  const right = new Map(rows.map((row) => [row.target_id, row.target ?? 'Missing entry']));
  const height = Math.max(112, rows.length * 56);
  function y(entries: Map<string, string>, id: string) {
    return ((Array.from(entries.keys()).indexOf(id) + 0.5) * height) / entries.size;
  }
  function shorten(value: string, n: number) {
    const chars = Array.from(value);
    return chars.length > n ? chars.slice(0, n - 1).join('') + '…' : value;
  }
  return (
    <svg className="insight-graph" viewBox={'0 0 700 ' + height} aria-hidden="true">
      <defs>
        <marker id={marker} markerWidth="7" markerHeight="7" refX="6" refY="3" orient="auto">
          <path d="M0 0 L6 3 L0 6 Z" fill="currentColor" />
        </marker>
      </defs>
      {rows.map((row, index) => {
        const sy = y(left, row.anchor.source.document_id),
          ty = y(right, row.target_id),
          cy = ((index + 0.5) * height) / rows.length;
        return (
          <g key={index}>
            <path
              d={[
                'M 160',
                sy,
                'C 210',
                sy,
                '200',
                cy,
                '245',
                cy,
                'H 455 C 500',
                cy,
                '490',
                ty,
                '539',
                ty,
              ].join(' ')}
              fill="none"
              stroke="currentColor"
              strokeWidth="1.5"
              strokeDasharray={row.classification === 'accepted' ? undefined : '5 4'}
              markerEnd={'url(#' + marker + ')'}
            />
            <rect x="245" y={cy - 13} width="210" height="26" rx="6" />
            <text x="350" y={cy + 4} textAnchor="middle">
              {start + index + 1}. {shorten(row.label, 22)}
            </text>
          </g>
        );
      })}
      {[left, right].map((entries, i) =>
        Array.from(entries).map(([id, name]) => (
          <g key={i + '-' + id}>
            <rect x={i ? 540 : 1} y={y(entries, id) - 16} width="159" height="32" rx="6" />
            <text x={i ? 620 : 80} y={y(entries, id) + 4} textAnchor="middle">
              {shorten(name, 18)}
            </text>
          </g>
        )),
      )}
    </svg>
  );
}

/** A changed date invalidates old results before a second request can be sent. This is
 * private author research, independent of series reader releases and AI disclosure. */
export function RelationshipHistory({
  workspace,
  board,
  onOpen,
  onOpenEntry,
  busy,
}: PlanningProps) {
  const [year, setYear] = useState('');
  const [order, setOrder] = useState('');
  const [pov, setPov] = useState('');
  const [search, setSearch] = useState('');
  const [authority, setAuthority] = useState('all');
  const [page, setPage] = useState(0);
  // A manual workspace refresh replaces the board even if planning.json was unchanged.
  const [loaded, setLoaded] = useState<{ board: PlanningProps['board']; history: History }>();
  const history = loaded?.board === board ? loaded.history : undefined;
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');
  const request = useRef(0);
  const entries = ownedSceneReferences(workspace.world_entries, workspace.project_id);
  const cutoff = year.trim() === '' ? null : Number(year);
  const position = order.trim() === '' ? null : Number(order);
  const validYear =
    cutoff === null ||
    (/^-?\d+$/.test(year.trim()) &&
      Number.isInteger(cutoff) &&
      cutoff >= -2147483648 &&
      cutoff <= 2147483647);
  const invalid =
    !validYear ||
    !validOrder(position) ||
    (position !== null && !/^\d+$/.test(order.trim())) ||
    ((position !== null || !!pov) && cutoff === null);
  const filtered =
    history?.rows.filter(
      (row) =>
        (authority === 'all' || row.classification === authority) &&
        [row.anchor.title, row.target ?? row.target_id, row.label, row.anchor.quote].some((value) =>
          value.toLowerCase().includes(search.trim().toLowerCase()),
        ),
    ) ?? [];
  const start = page * pageSize;
  const shown = filtered.slice(start, start + pageSize);
  /** A changed filter discards late completions. Keep the current job serialized. */
  function clear() {
    request.current++;
    setLoaded(undefined);
    setPage(0);
    setError('');
    setAuthority('all');
  }
  /** Capture the exact authored date used for this local assessment. */
  async function load() {
    if (invalid || pending || busy) return;
    clear();
    const id = request.current;
    setPending(true);
    try {
      const result = await invokeCommand<History>('planning_insights', {
        request: {
          ...planningOwner(workspace),
          cutoff,
          cutoff_order: position,
          viewpoint_id: pov || null,
        },
      });
      if (request.current === id) setLoaded({ board, history: result });
    } catch {
      if (request.current === id)
        setError('Could not verify the project or viewpoint. Refresh and try again.');
    } finally {
      setPending(false);
    }
  }
  /** The shell revalidates the exact owner, field and wording before opening the fact. */
  async function open(anchor: EvidenceAnchor) {
    const id = request.current;
    const verified = await onOpen(anchor).catch(() => false);
    if (id === request.current && !verified)
      setError('The source could not be verified. Reload relationships before opening it.');
  }
  return (
    <section aria-label="Relationship history">
      <header>
        <h3>Relationship history</h3>
        <span>Author research · Shared world</span>
      </header>
      <p>
        Only directed links recorded on saved facts appear. Leave the year blank for all dates and
        review states. Dated views show eligible facts at that time. A restricted claim needs a
        verified viewpoint.
      </p>
      <div className="insight-line">
        <label>
          As of year
          <input
            type="text"
            inputMode="numeric"
            placeholder="All dates"
            value={year}
            onChange={(e) => {
              clear();
              setYear(e.target.value);
            }}
          />
        </label>
        <label>
          Within-year order
          <input
            type="text"
            inputMode="numeric"
            placeholder="Whole year"
            value={order}
            onChange={(e) => {
              clear();
              setOrder(e.target.value);
            }}
          />
        </label>
        <label>
          Viewpoint
          <select
            value={pov}
            onChange={(e) => {
              clear();
              setPov(e.target.value);
            }}
          >
            <option value="">No viewpoint selected</option>
            {entries.map((entry) => (
              <option key={entry.id} value={entry.id}>
                {entry.name}
              </option>
            ))}
          </select>
        </label>
        <button type="button" disabled={pending || busy || invalid} onClick={() => void load()}>
          {pending ? 'Loading…' : 'Load relationships'}
        </button>
      </div>
      {invalid && (
        <p role="alert">
          Use a whole year before choosing an order or viewpoint. Order must be zero or greater.
        </p>
      )}
      {error && <p role="alert">{error}</p>}
      {history && (
        <>
          <p role="status">
            {history.checked} of {history.total} entries inspected · {filtered.length} matching
            relationships
          </p>
          {(history.checked !== history.total || history.invalid || history.truncated) && (
            <p className="insight-warning">
              Partial coverage.{' '}
              {history.checked !== history.total
                ? 'Unavailable or oversized entries were skipped. '
                : ''}
              {history.invalid ? 'Some identities or dependencies could not be verified. ' : ''}
              {history.truncated ? 'The relationship result limit was reached.' : ''}
            </p>
          )}
          <div className="insight-line">
            <label>
              Find a relationship
              <input
                type="search"
                value={search}
                onChange={(e) => {
                  setSearch(e.target.value);
                  setPage(0);
                }}
              />
            </label>
            <label>
              Fact assessment
              <select
                value={authority}
                onChange={(e) => {
                  setAuthority(e.target.value);
                  setPage(0);
                }}
              >
                <option value="all">All assessments</option>
                {[...new Set(history.rows.map((r) => r.classification))].sort().map((state) => (
                  <option key={state} value={state}>
                    {state}
                  </option>
                ))}
              </select>
            </label>
          </div>
          {!shown.length ? (
            <p>No links matched. Unrecorded relationships cannot be inferred.</p>
          ) : (
            <>
              <details open>
                <summary>Relationship graph · Current page</summary>
                <Graph rows={shown} start={start} />
                <small>
                  Arrows point from the fact owner to its recorded target. Dashed arrows need
                  review.
                </small>
              </details>
              <ol className="insight-links" aria-label="Directed relationships" start={start + 1}>
                {shown.map((row, i) => (
                  <li key={i}>
                    <strong>
                      {row.anchor.title} → {row.label} →{' '}
                      {row.target ?? 'Missing entry (' + row.target_id + ')'}
                    </strong>
                    <p>
                      {row.status} · {row.classification} · From{' '}
                      {orderedYear(row.from, row.from_order, 'unspecified')}{' '}
                      {cutoff === null
                        ? 'to ' + orderedYear(row.to, row.to_order, 'unspecified')
                        : 'as of ' + orderedYear(cutoff, position)}
                    </p>
                    <p>{row.reason}</p>
                    <blockquote>{row.anchor.quote}</blockquote>
                    <div className="insight-line">
                      <button type="button" disabled={busy} onClick={() => void open(row.anchor)}>
                        Open source fact
                      </button>
                      {row.target && (
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() => onOpenEntry(row.target_id)}
                        >
                          Open {row.target}
                        </button>
                      )}
                    </div>
                  </li>
                ))}
              </ol>
              {filtered.length > pageSize && (
                <div className="insight-line">
                  <button type="button" disabled={!page} onClick={() => setPage(page - 1)}>
                    Previous relationships
                  </button>
                  <span>
                    Page {page + 1} of {Math.ceil(filtered.length / pageSize)}
                  </span>
                  <button
                    type="button"
                    disabled={start + pageSize >= filtered.length}
                    onClick={() => setPage(page + 1)}
                  >
                    Next relationships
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
