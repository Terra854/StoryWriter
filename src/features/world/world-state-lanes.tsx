/** Compare saved world facts at an explicit cutoff without disclosing a withheld claim. */
import { useRef, useState } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { EvidenceAnchor } from '../search/story-memory.types';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { ownedSceneReferences } from '../editor/scene-time';
import { orderedYear, validOrder } from './chronology';
import { TimeOrderField } from './time-order-field';
import './world-state-lanes.css';

/** A count without a snippet is the only representation of excluded evidence. */
interface Lane {
  id: string;
  name: string;
  rows: { known: boolean; anchor: EvidenceAnchor; reason: string }[];
  omitted: number;
  withheld: Record<string, number>;
}

interface Snapshot {
  lanes: Lane[];
  skipped: string[];
  partial: boolean;
}

interface Props {
  workspace: ProjectWorkspace;
  year: number;
  onOpen: (anchor: EvidenceAnchor) => Promise<boolean | undefined>;
  disabled?: boolean;
  editingEvent?: boolean;
}

const explanations: Record<string, string> = {
  future: 'later than cutoff',
  expired: 'expired',
  unknown_time: 'uncertain date or order',
  not_known: 'knowledge not established by cutoff',
  disputed: 'disputed',
  proposed: 'awaiting approval',
  rejected: 'rejected',
  deprecated: 'withdrawn',
  invalid: 'unverified source or link',
};

/** A project switch or timeline jump must not reuse a previous owner's choices or results. */
export function WorldStateLanes(props: Props) {
  const { project_id, root_path, resolved_root } = props.workspace;
  return (
    <LaneReader
      key={JSON.stringify([project_id, root_path, resolved_root, props.year])}
      {...props}
    />
  );
}

/** Loading is explicit. A late response cannot restore a discarded date or character. */
function LaneReader({ workspace, year, onOpen, disabled, editingEvent }: Props) {
  const entries = ownedSceneReferences(workspace.world_entries, workspace.project_id);
  // Two distinct entries may legitimately share a name. Keep the choice explicit.
  const counts = new Map<string, number>();
  for (const { name } of entries) counts.set(name, (counts.get(name) ?? 0) + 1);
  const names = new Map(
    entries.map(({ id, name }) => [id, counts.get(name) === 1 ? name : name + ' · ' + id]),
  );
  const [subjects, setSubjects] = useState<string[]>(() => entries.slice(0, 1).map((e) => e.id));
  const [cutoff, setCutoff] = useState<number | null>(year);
  const [order, setOrder] = useState<number | null>(null);
  const [pov, setPov] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [loaded, setLoaded] = useState<{ workspace: ProjectWorkspace; result: Snapshot }>();
  const data = loaded?.workspace === workspace ? loaded.result : undefined;
  const request = useRef(0);
  const invalid =
    cutoff == null ||
    !Number.isInteger(cutoff) ||
    cutoff < -2147483648 ||
    cutoff > 2147483647 ||
    !validOrder(order);
  const missing = subjects.some((id) => !names.has(id)) || (!!pov && !names.has(pov));

  /** Drop both a completed inspection and any response still crossing the bridge. */
  function clear() {
    request.current++;
    setError('');
    setLoaded(undefined);
  }

  /** Native classification reads saved facts only, independently of unsaved world notes. */
  async function inspect() {
    if (busy || disabled || invalid || !subjects.length || missing || !workspace.resolved_root)
      return;
    clear();
    const current = request.current;
    setBusy(true);
    try {
      const result = await invokeCommand<Snapshot>('world_state_lanes', {
        request: {
          project_path: workspace.root_path,
          project_id: workspace.project_id,
          resolved_root: workspace.resolved_root,
          entry_ids: subjects,
          year: cutoff,
          cutoff_order: order,
          viewpoint_id: pov || null,
        },
      });
      if (current === request.current) setLoaded({ workspace, result });
    } catch {
      if (current === request.current)
        setError('Could not verify the project or viewpoint. Refresh and try again.');
    } finally {
      setBusy(false);
    }
  }

  /** The normal citation route rechecks the exact fact before navigating away. */
  async function open(anchor: EvidenceAnchor) {
    const current = request.current;
    if (!(await onOpen(anchor).catch(() => false)) && current === request.current) {
      clear();
      setError('The source could not be verified. Inspect the saved facts again.');
    }
  }

  return (
    <section className="tl-editor world-lanes" aria-label="World-state lanes">
      <strong>World-state lanes</strong>
      {!entries.length ? (
        <p>Add a world entry to inspect saved facts.</p>
      ) : (
        <>
          <p>Compare up to four entries. Only approved facts valid at this cutoff can appear.</p>
          <div className="row-2">
            <label className="field">
              Cutoff year
              <input
                type="number"
                value={cutoff ?? ''}
                onChange={(e) => {
                  clear();
                  setCutoff(e.target.value === '' ? null : e.target.valueAsNumber);
                }}
              />
            </label>
            <TimeOrderField
              label="Cutoff order"
              placeholder="Whole year"
              value={order}
              onChange={(value) => {
                clear();
                setOrder(value);
              }}
            />
          </div>
          <label className="field">
            Viewpoint
            <select
              value={pov}
              onChange={(e) => {
                clear();
                setPov(e.target.value);
              }}
            >
              <option value="">No viewpoint selected</option>
              {pov && !names.has(pov) && <option value={pov}>Missing viewpoint</option>}
              {entries.map((e) => (
                <option key={e.id} value={e.id}>
                  {names.get(e.id)}
                </option>
              ))}
            </select>
          </label>
          <label className="field">
            Add entry
            <select
              value=""
              disabled={subjects.length >= 4}
              onChange={(e) => {
                if (!e.target.value) return;
                clear();
                setSubjects([...subjects, e.target.value]);
              }}
            >
              <option value="">Choose an entry…</option>
              {entries
                .filter((e) => !subjects.includes(e.id))
                .map((e) => (
                  <option key={e.id} value={e.id}>
                    {names.get(e.id)}
                  </option>
                ))}
            </select>
          </label>
          <div className="lane-selection">
            {subjects.map((id) => (
              <button
                type="button"
                key={id}
                className="btn-ghost"
                aria-label={'Remove ' + (names.get(id) ?? 'missing entry') + ' lane'}
                onClick={() => {
                  clear();
                  setSubjects(subjects.filter((other) => other !== id));
                }}
              >
                {names.get(id) ?? 'Missing entry'} ×
              </button>
            ))}
          </div>
          {invalid && (
            <p role="alert">
              Use a whole year and a nonnegative whole order, or leave order blank.
            </p>
          )}
          {missing && <p role="alert">Remove or replace the missing selection.</p>}
          {!workspace.resolved_root && <p role="alert">Reopen the project to verify its folder.</p>}
          <button
            type="button"
            className="btn-primary"
            disabled={
              busy || disabled || invalid || !subjects.length || missing || !workspace.resolved_root
            }
            onClick={() => void inspect()}
          >
            {busy ? 'Inspecting…' : 'Inspect saved facts'}
          </button>
          {error && <p role="alert">{error}</p>}
          {data && (
            <>
              <p role="status">
                As of {orderedYear(cutoff, order)} · {data.lanes.length} of {subjects.length}{' '}
                selected {subjects.length === 1 ? 'lane' : 'lanes'} checked
              </p>
              {editingEvent && <p>Finish the event draft before opening a source.</p>}
              {(data.skipped.length > 0 || data.partial) && (
                <p className="lane-warning">
                  Partial coverage.{' '}
                  {data.skipped.length > 0 &&
                    'Skipped ' +
                      data.skipped.map((id) => names.get(id) ?? 'missing entry').join(', ') +
                      '. '}
                  Some sources were unavailable or over the scan limit.
                </p>
              )}
              {data.lanes.map((lane) => (
                <article key={lane.id} aria-label={lane.name + ' state'}>
                  <strong>{names.get(lane.id) ?? lane.name}</strong>
                  {!lane.rows.length && <p>No eligible saved facts.</p>}
                  {lane.rows.map((row) => (
                    <div className="lane-fact" key={row.anchor.field}>
                      <span>
                        {row.known ? 'Confirmed knowledge' : 'Unrestricted · knowledge unconfirmed'}
                      </span>
                      <p>
                        {row.anchor.quote}
                        {row.anchor.after ? '…' : ''}
                      </p>
                      {row.known && <small>{row.reason}</small>}
                      <button
                        type="button"
                        className="btn-ghost"
                        disabled={disabled || busy || editingEvent}
                        onClick={() => void open(row.anchor)}
                      >
                        Open source fact
                      </button>
                    </div>
                  ))}
                  {Object.keys(lane.withheld).length > 0 && (
                    <p>
                      Withheld ·{' '}
                      {Object.entries(lane.withheld)
                        .map(([key, n]) => n + ' ' + (explanations[key] ?? 'unverified'))
                        .join(' · ')}
                    </p>
                  )}
                  {lane.omitted > 0 && (
                    <p className="lane-warning">
                      {lane.omitted} additional eligible {lane.omitted === 1 ? 'fact' : 'facts'}{' '}
                      omitted. Open the entry to inspect all facts.
                    </p>
                  )}
                </article>
              ))}
            </>
          )}
          <details>
            <summary>Coverage limits</summary>
            <p>
              Saved facts only. Up to 24 excerpts per lane, 256 facts per entry and 2,048 facts
              across 128 linked entries within 8 MiB. An incomplete entry is skipped in full. No
              viewpoint means only unrestricted evidence can appear.
            </p>
          </details>
        </>
      )}
    </section>
  );
}
