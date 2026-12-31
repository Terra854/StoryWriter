/** Author-only release drafts. A fact reference never prefills or changes the text a reader sees. */
import { useEffect, useMemo, useState } from 'react';
import type { Disclosure, PlanningProps, Series } from '../types';
import type { WorldEntryFactDraft } from '../../world/edit-world-entries.types';
import { eligibleFacts, linkKey, readerChoices } from './reader';
import { ScenePosition } from './position';

/** Review text and its precise publication point before changing the series draft. */
export function ReleaseEditor({
  props,
  series,
  original,
  apply,
  cancel,
}: {
  props: PlanningProps;
  series: Series;
  original?: Disclosure;
  apply: (release: Disclosure) => void;
  cancel: () => void;
}) {
  const catalog = useMemo(() => readerChoices(props, series), [props, series]);
  const old = original ? catalog.locations.get(linkKey(original.at)) : undefined;
  // Never let a newly inserted scene at the previous index inherit an in-progress disclosure.
  const [selectedKey, setSelectedKey] = useState(
    original && old !== undefined ? linkKey(original.at) : '',
  );
  const selected = catalog.locations.get(selectedKey) ?? -1;
  const [text, setText] = useState(original?.text ?? '');
  const [entry, setEntry] = useState(original?.entry_id ?? '');
  const [fact, setFact] = useState(original?.fact_id ?? '');
  const [lookup, setLookup] = useState<{
    entry: string;
    facts: WorldEntryFactDraft[];
    error?: boolean;
  }>();
  const { workspace, tabs } = props;
  const entries =
    workspace.world_entries?.filter((e) => e.project_id === workspace.project_id) ?? [];
  const point = catalog.positions[selected];
  const facts = lookup?.entry === entry ? lookup.facts : [];
  const dirty = tabs.some(
    (t) =>
      t.kind === 'manuscript' &&
      t.storyId === point?.card.story_id &&
      (t.dirty || t.saving || t.pendingClose),
  );
  useEffect(() => {
    if (!entry) return;
    let live = true;
    void eligibleFacts({ workspace, tabs }, entry)
      .then((result) => {
        if (live) setLookup({ entry, facts: result.facts });
      })
      .catch(() => {
        if (live) setLookup({ entry, facts: [], error: true });
      });
    return () => {
      live = false;
    };
  }, [workspace, tabs, entry]);
  const available =
    !dirty &&
    point?.card.scene_id &&
    text.trim() &&
    text.length <= 16000 &&
    (!entry || facts.some((f) => f.id === fact));
  return (
    <section aria-label="Release draft" className="series-box">
      <h4>{original ? 'Edit release' : 'New release'}</h4>
      <p>
        Choose the first scene where the reader may know this information. Only saved written scenes
        with an assigned identity can be used.
      </p>
      {original && old === undefined && (
        <p role="alert">
          The original scene moved or is no longer verified. Choose a position explicitly to repair
          this release.
        </p>
      )}
      <ScenePosition
        author
        positions={catalog.positions}
        value={selected}
        choose={(index) => {
          const card = catalog.positions[index]?.card;
          setSelectedKey(card?.scene_id ? linkKey({ ...card, scene_id: card.scene_id }) : '');
        }}
      />
      {dirty && (
        <p role="alert">Save the open manuscript changes and refresh before linking this scene.</p>
      )}
      <label>
        Reader-visible text
        <textarea
          rows={4}
          maxLength={16000}
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
      </label>
      <p>
        Write exactly what may appear in reader search and optional advice. A supporting fact is
        private, including its name and wording.
      </p>
      <label>
        Supporting entry (optional)
        <select
          value={entry}
          onChange={(e) => {
            setLookup(undefined);
            setEntry(e.target.value);
            setFact('');
          }}
        >
          <option value="">No fact link</option>
          {entry && !entries.some((e) => e.id === entry) && (
            <option value={entry}>Missing entry</option>
          )}
          {entries.map((e) => (
            <option key={e.id} value={e.id}>
              {e.name} · {e.id}
            </option>
          ))}
        </select>
      </label>
      {entry && (
        <>
          <label>
            Accepted fact
            <select value={fact} onChange={(e) => setFact(e.target.value)}>
              <option value="">Choose a fact…</option>
              {fact && !facts.some((f) => f.id === fact) && (
                <option value={fact}>Unavailable fact</option>
              )}
              {facts.map((f) => (
                <option key={f.id} value={f.id!}>
                  {f.predicate} · {f.value} · {f.id}
                </option>
              ))}
            </select>
          </label>
          {lookup?.entry !== entry ? (
            <p role="status">Checking facts…</p>
          ) : lookup.error ? (
            <p role="alert">
              Could not verify this entry. Save pending changes and check its owner.
            </p>
          ) : (
            !facts.length && <p>No undisputed accepted facts available.</p>
          )}
          {facts.some((f) => f.id === fact) && (
            <button type="button" className="chip" onClick={() => props.onOpenEntry(entry, fact)}>
              Inspect source fact
            </button>
          )}
        </>
      )}
      {point && (
        <p>
          Release at {point.label} · {point.card.chapter_title} · {point.card.label}
        </p>
      )}
      <div className="series-row">
        <button
          type="button"
          className="chip on"
          disabled={!available || props.busy}
          onClick={() => {
            if (!point?.card.scene_id || !available) return;
            const { story_id, chapter_id, scene_id, label } = point.card;
            apply({
              id: original?.id ?? globalThis.crypto.randomUUID(),
              at: { story_id, chapter_id, scene_id, label },
              text,
              entry_id: entry || null,
              fact_id: entry ? fact : null,
            });
          }}
        >
          Keep in series draft
        </button>
        <button type="button" className="chip" onClick={cancel}>
          Cancel release
        </button>
      </div>
    </section>
  );
}

/** Page through author-only text. Missing owners are visible and can be removed or reassigned. */
export function Releases({
  props,
  series,
  edit,
  remove,
}: {
  props: PlanningProps;
  series: Series;
  edit?: (row: Disclosure) => void;
  remove?: (row: Disclosure) => void;
}) {
  const [page, setPage] = useState(0);
  const { locations, positions } = readerChoices(props, series);
  const end = Math.max(0, Math.ceil(series.disclosures.length / 10) - 1),
    at = Math.min(end, page);
  return (
    <section aria-label="Release list">
      <h4>Reader releases · {series.disclosures.length}</h4>
      {!series.disclosures.length && (
        <p>Nothing is released. Add the exact wording readers may learn at a scene.</p>
      )}
      {series.disclosures.slice(at * 10, (at + 1) * 10).map((row) => {
        const point = positions[locations.get(linkKey(row.at)) ?? -1];
        return (
          <article key={row.id}>
            <strong>
              {point
                ? point.label + ' · ' + point.card.chapter_title + ' · ' + point.card.label
                : 'Needs repair · ' + row.at.label}
            </strong>
            <blockquote>{row.text}</blockquote>
            <div className="series-row">
              {edit && (
                <button className="chip" type="button" onClick={() => edit(row)}>
                  {point ? 'Edit release' : 'Repair release'}
                </button>
              )}
              {remove && (
                <button className="chip" type="button" onClick={() => remove(row)}>
                  Remove release
                </button>
              )}
              {!edit && point && (
                <button
                  className="chip"
                  type="button"
                  onClick={() => props.onOpenScene(point.card)}
                >
                  Open scene
                </button>
              )}
              {!edit && row.entry_id && row.fact_id && (
                <button
                  className="chip"
                  type="button"
                  onClick={() => props.onOpenEntry(row.entry_id!, row.fact_id!)}
                >
                  Inspect source fact
                </button>
              )}
            </div>
          </article>
        );
      })}
      {end > 0 && (
        <div className="series-row">
          <button type="button" className="chip" disabled={!at} onClick={() => setPage(at - 1)}>
            Previous releases
          </button>
          <span>
            {at + 1} of {end + 1}
          </span>
          <button
            type="button"
            className="chip"
            disabled={at >= end}
            onClick={() => setPage(at + 1)}
          >
            Next releases
          </button>
        </div>
      )}
    </section>
  );
}
