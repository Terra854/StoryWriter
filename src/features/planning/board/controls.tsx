/** Keyboard-accessible alternatives to dragging. Editing a date submits only date fields. */
import { useState } from 'react';
import type { SceneRequest, ScenePreview } from '../../editor/scene-change';
import type { SceneRecord } from '../../editor/scene-plan';
import { ownedSceneReferences } from '../../editor/scene-time';
import type { ProjectWorkspace } from '../../workspace/projectWorkspace.types';
import { sceneYear, sceneOrder } from '../../editor/scene-time';
import type { WorkspaceTimelineEvent } from '../../workspace/projectWorkspace.types';
import type { BoardData, Card } from '../types';

/** All operations pass through the same native preview and tab guards. */
export type Preview = (ids: string[], action: SceneRequest['action']) => void;

/** A move slot is measured after removing the old scene. Empty chapters have a single slot. */
export function MoveForm({
  card,
  board,
  preview,
  blocked,
}: {
  card: Card;
  board: BoardData;
  preview: Preview;
  blocked: Set<string>;
}) {
  const [chapter, setChapter] = useState(card.chapter_id);
  const [position, setPosition] = useState(card.index === 0 ? 2 : 1);
  const same = chapter === card.chapter_id;
  const count = board.cards.filter((c) => c.chapter_id === chapter && c.index != null).length;
  const maximum = count + Number(!same);
  const destination = board.cards.find(
    (c) =>
      c.chapter_id === chapter &&
      c.index === position - 1 + Number(same && card.index != null && position - 1 >= card.index),
  );
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        preview(same ? [chapter] : [card.chapter_id, chapter], {
          kind: 'move',
          index: card.index,
          to: position - 1,
        });
      }}
    >
      <label>
        Destination chapter
        <select
          value={chapter}
          onChange={(e) => {
            setChapter(e.target.value);
            setPosition(1);
          }}
        >
          {board.chapters.map((c) => (
            <option key={c.id} value={c.id} disabled={blocked.has(c.id)}>
              {c.title} · {c.id}
            </option>
          ))}
        </select>
      </label>
      <label>
        Final position
        <input
          type="number"
          min={1}
          max={maximum}
          required
          value={position || ''}
          onChange={(e) => setPosition(Number(e.target.value))}
        />
      </label>
      <span>
        of {maximum}
        {destination ? ' · before ' + destination.label : ' · at end'}
      </span>
      <button
        className="btn-primary"
        disabled={
          blocked.has(chapter) ||
          position < 1 ||
          position > maximum ||
          (same && card.index === position - 1)
        }
      >
        Review move
      </button>
    </form>
  );
}

/** An event anchor inherits its order unless the author enters an explicit value, including zero. */
export function DateForm({
  card,
  events,
  preview,
}: {
  card: Card;
  events: Map<string, WorkspaceTimelineEvent>;
  preview: Preview;
}) {
  const [event, setEvent] = useState(card.plan.event ?? '');
  const [year, setYear] = useState(String(card.plan.year ?? ''));
  const [offset, setOffset] = useState(String(card.plan.offset ?? 0));
  const [order, setOrder] = useState(String(card.plan.time_order ?? ''));
  const selected = events.get(event);
  const plan = {
    year: event || year === '' ? null : Number(year),
    event: event || null,
    offset: event ? Number(offset) : 0,
    time_order: (!event && !year) || order === '' ? null : Number(order),
  };
  const source = selected ? [selected] : [];
  const resolved = sceneYear(plan, source);
  const within = sceneOrder(plan, source);
  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        if (event && resolved == null) return;
        preview([card.chapter_id], {
          kind: 'plan',
          index: card.index,
          plan,
          ...(selected && { expectedEvent: selected }),
        });
      }}
    >
      <label>
        Date based on
        <select
          value={event}
          onChange={(e) => {
            setEvent(e.target.value);
            setYear('');
            setOffset('0');
            setOrder('');
          }}
        >
          <option value="">Year or unknown</option>
          {event && !selected && <option value={event}>Missing event</option>}
          {[...events.values()].map((item) => (
            <option
              key={item.id}
              value={item.id}
              disabled={sceneYear({ event: item.id }, [item]) == null}
            >
              {item.title} · {item.year ?? 'Unknown'} · {item.id}
            </option>
          ))}
        </select>
      </label>
      {event ? (
        <label>
          Years from event
          <input
            type="number"
            min={-2147483648}
            max={2147483647}
            required
            value={offset}
            onChange={(e) => setOffset(e.target.value)}
          />
        </label>
      ) : (
        <label>
          Scene year
          <input
            type="number"
            min={-2147483648}
            max={2147483647}
            placeholder="Unknown"
            value={year}
            onChange={(e) => {
              setYear(e.target.value);
              if (!e.target.value) setOrder('');
            }}
          />
        </label>
      )}
      <label>
        Within-year order
        <input
          type="number"
          min={0}
          max={2147483647}
          disabled={resolved == null}
          value={order}
          placeholder={selected?.time_order != null ? 'Inherit ' + selected.time_order : 'Unknown'}
          onChange={(e) => setOrder(e.target.value)}
        />
      </label>
      <span>
        {resolved == null
          ? event
            ? 'Choose an exact event and valid offset.'
            : 'Date unknown'
          : 'Year ' +
            resolved +
            (within == null
              ? ' · order unknown'
              : ' · order ' + within + (!order && selected ? ' (inherited)' : ''))}
      </span>
      <button className="btn-primary" disabled={!!event && resolved == null}>
        Review date
      </button>
    </form>
  );
}

/** Unwritten plans get durable identities only after approval of the metadata-only change. */
export function NewPlan({
  board,
  blocked,
  preview,
}: {
  board: BoardData;
  blocked: Set<string>;
  preview: Preview;
}) {
  const [chapter, setChapter] = useState(board.chapters.find((c) => !blocked.has(c.id))?.id ?? '');
  const [title, setTitle] = useState('');
  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        preview([chapter], { kind: 'plan', unwritten: true, title: title.trim() });
      }}
    >
      <label>
        Chapter
        <select value={chapter} onChange={(e) => setChapter(e.target.value)}>
          {board.chapters.map((c) => (
            <option key={c.id} value={c.id} disabled={blocked.has(c.id)}>
              {c.title} · {c.id}
            </option>
          ))}
        </select>
      </label>
      <label>
        Working title
        <input required maxLength={200} value={title} onChange={(e) => setTitle(e.target.value)} />
      </label>
      <button className="btn-primary" disabled={!chapter || blocked.has(chapter) || !title.trim()}>
        Review planned scene
      </button>
    </form>
  );
}

/** Explain the tested effect of the change. Full metadata and any unknown extensions stay on disk. */
function describe(
  record: SceneRecord,
  world: Map<string, string>,
  events: Map<string, WorkspaceTimelineEvent>,
) {
  const { index, plan } = record;
  const event = plan.event ? events.get(plan.event) : undefined;
  const matched = event ? [event] : [];
  const year = sceneYear(plan, matched);
  const order = sceneOrder(plan, matched);
  const ref = (id: string) => world.get(id) ?? 'Missing reference (' + id + ')';
  return [
    (index == null ? (record.prefix ? 'Detached' : 'Planned') : 'Scene ' + (index + 1)) +
      ' · ' +
      (plan.title || 'Untitled'),
    plan.status,
    plan.event && (event?.title ?? 'Missing event') + ' · offset ' + (plan.offset ?? 0),
    year == null
      ? 'Date unknown'
      : 'Year ' +
        year +
        (order == null
          ? ' · order unknown'
          : ' · order ' + order + (event && plan.time_order == null ? ' (inherited)' : '')),
    plan.pov && 'Viewpoint · ' + ref(plan.pov),
    plan.location && 'Location · ' + ref(plan.location),
    plan.participants?.length ? 'Participants · ' + plan.participants.map(ref).join(', ') : null,
    plan.notes,
  ]
    .filter(Boolean)
    .join('\n');
}

/** Show the complete before and after for the affected chapters only, and expose private plans
 * here on explicit review. A title or date edit never hides an accompanying prose change. */
export function Review({
  preview,
  workspace,
}: {
  preview: ScenePreview;
  workspace: ProjectWorkspace;
}) {
  const world = new Map(
    ownedSceneReferences(workspace.world_entries, workspace.project_id).map((r) => [r.id, r.name]),
  );
  const events = new Map(
    ownedSceneReferences(workspace.timeline_events, workspace.project_id).map((r) => [r.id, r]),
  );
  return (
    <>
      {preview.changes.map((change) => (
        <section key={change.id}>
          <h4>{change.title}</h4>
          {change.before === change.after ? (
            <p>Chapter text stays unchanged.</p>
          ) : (
            <div className="board-columns">
              <div>
                Before<pre>{change.before || '(Empty chapter)'}</pre>
              </div>
              <div>
                After<pre>{change.after || '(Empty chapter)'}</pre>
              </div>
            </div>
          )}
          <div className="board-columns">
            {(
              [
                ['Current plans', change.previous],
                ['Proposed plans', change.records],
              ] as const
            ).map(([name, records]) => (
              <div key={name}>
                <strong>{name}</strong>
                {!records?.length ? (
                  <p>None</p>
                ) : (
                  <pre>{records.map((r) => describe(r, world, events)).join('\n\n')}</pre>
                )}
              </div>
            ))}
          </div>
        </section>
      ))}
    </>
  );
}
