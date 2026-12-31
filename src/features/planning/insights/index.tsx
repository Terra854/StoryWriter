/** Saved, source-linked narrative coverage and private fact exploration for authors. */
import { useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { Card, PlanningProps } from '../types';
import { coverage } from './coverage';
import { RelationshipHistory } from './relationships';
import './insights.css';

/** Reset search, selection and pending requests whenever the open owner changes. */
export function PlanningInsights(props: PlanningProps) {
  const { workspace, storyId } = props;
  return (
    <div
      className="planning-insights"
      key={JSON.stringify([
        workspace.project_id,
        workspace.resolved_root,
        workspace.root_path,
        storyId,
      ])}
    >
      <NarrativeCoverage {...props} />
      <RelationshipHistory {...props} />
    </div>
  );
}

/** Preserve bounded DOM work while still offering direct keyboard access to every source. */
function SceneSources({
  cards,
  dirty,
  maximum,
  onOpenScene,
  focusCard,
}: {
  cards: Card[];
  dirty: Set<string | null>;
  maximum: number;
  onOpenScene: (card: Card) => void;
  focusCard?:Card;
}) {
  const [page, setPage] = useState(() => Math.max(0,Math.floor(cards.indexOf(focusCard!) / 10)));
  const destination = useRef<HTMLButtonElement>(null);
  useLayoutEffect(() => { destination.current?.focus(); }, [focusCard]);
  const index = Math.min(page, Math.max(0, Math.ceil(cards.length / 10) - 1));
  if (!cards.length) return <p>No matching written scenes.</p>;
  return (
    <div className="insight-scenes">
      <ol start={index * 10 + 1}>
        {cards.slice(index * 10, index * 10 + 10).map((card, i) => (
          <li key={i}>
            <button
              type="button"
              disabled={dirty.has(card.chapter_id)}
              ref={card===focusCard?destination:undefined}
              onClick={() => onOpenScene(card)}
            >
              {card.chapter_title} · Scene {(card.index ?? 0) + 1}
              {card.label ? ' · ' + card.label : ''}
            </button>
            <span className="insight-bar" aria-hidden="true">
              <i style={{ width: (maximum ? (card.words / maximum) * 100 : 0) + '%' }} />
            </span>
            <span>
              {card.words.toLocaleString()} words
              {dirty.has(card.chapter_id) ? ' · Save and refresh' : ''}
            </span>
          </li>
        ))}
      </ol>
      {cards.length > 10 && (
        <div className="insight-line">
          <button type="button" disabled={!index} onClick={() => setPage(index - 1)}>
            Previous scenes
          </button>
          <span>
            {index + 1} / {Math.ceil(cards.length / 10)}
          </span>
          <button
            type="button"
            disabled={(index + 1) * 10 >= cards.length}
            onClick={() => setPage(index + 1)}
          >
            Next scenes
          </button>
        </div>
      )}
    </div>
  );
}

/** Counts are descriptive. Plot, POV and participant coverage retain independent denominators. */
function NarrativeCoverage({
  workspace,
  storyId,
  board,
  tabs,
  data,
  position,
  focusCard,
  onOpenScene,
  onOpenPlan,
  onOpenEntry,
}: PlanningProps) {
  const report = useMemo(
    () => coverage({ workspace, storyId, board, tabs, data }),
    [workspace, storyId, board, tabs, data],
  );
  const [filter, setFilter] = useState(position?.filter ?? 'all');
  const [query, setQuery] = useState('');
  const [limit, setLimit] = useState(12);
  const term = query.trim().toLowerCase();
  const people = report.people.filter((p) => p.name.toLowerCase().includes(term));
  const tracks = report.tracks.filter((t) => t.track.title.toLowerCase().includes(term));
  const selectedPerson = report.people.find(
    (p) =>
      filter === 'pov:' + p.id ||
      filter === 'participant:' + p.id ||
      filter === 'presence:' + p.id ||
      filter === 'gap:' + p.id,
  );
  const selectedTrack = report.tracks.find((t) => filter === 'track:' + t.track.id);
  const groups: Record<string, [string, Card[]]> = {
    all: ['All written scenes', report.written],
    untagged: ['No POV assigned', report.unassigned],
    missing: ['Missing or ambiguous world references', report.missing],
    unlisted: ['No verified participants', report.unlisted],
    plotted: ['Scenes linked to plots', report.plotted],
    unplotted: ['No linked plot', report.unplotted],
  };
  let selected = groups[filter] ?? groups.all;
  if (selectedTrack) selected = [selectedTrack.track.title, selectedTrack.scenes];
  if (selectedPerson) {
    const p = selectedPerson;
    if (filter.startsWith('pov:')) selected = [p.name + ' · POV', p.pov];
    else if (filter.startsWith('participant:'))
      selected = [p.name + ' · Participant', p.participant];
    else if (filter.startsWith('gap:') && p.gap)
      selected = [p.name + ' · Longest gap endpoints', [p.gap.before, p.gap.after]];
    else selected = [p.name + ' · POV or participant', p.scenes];
  }
  const total = report.written.length;
  return (
    <section aria-label="Narrative coverage">
      <header>
        <h3>Narrative coverage</h3>
        <span>
          Saved storyboard · {board.chapters.length}{' '}
          {board.chapters.length === 1 ? 'chapter' : 'chapters'}
        </span>
      </header>
      <p>
        Counts use authored scene tags and links. A mention alone does not establish presence. Open
        drafts are excluded.
      </p>
      {!!report.dirty.size && (
        <p role="status">
          {report.dirty.size} {report.dirty.size === 1 ? 'chapter has' : 'chapters have'} unsaved
          changes or newer versions. Save and refresh before opening their scenes.
        </p>
      )}
      {!!board.omissions.length && (
        <details>
          <summary>Partial coverage · {board.omissions.length} omissions</summary>
          <ul>
            {board.omissions.slice(0, 50).map((reason, i) => (
              <li key={i}>{reason}</li>
            ))}
          </ul>
          {board.omissions.length > 50 && <p>See the storyboard for remaining omissions.</p>}
        </details>
      )}
      <div className="insight-stats">
        <div>
          <strong>{total} written</strong>
          <span>
            {report.planned.length} unwritten · {report.excluded} detached or ambiguous records
            excluded
          </span>
        </div>
        <div>
          <strong>
            {report.tagged} of {total} with POV
          </strong>
          <span>
            {report.unassigned.length} unassigned ·{' '}
            {total - report.tagged - report.unassigned.length} unknown
          </span>
        </div>
        <div>
          <strong>
            {report.participation} of {total} with participants
          </strong>
          <span>
            {report.missing.length} {report.missing.length === 1 ? 'scene' : 'scenes'} with
            unresolved world references
          </span>
        </div>
        <div>
          <strong>
            {report.plotted.length} of {total} linked to plots
          </strong>
          <span>
            {report.stale} unverified {report.stale === 1 ? 'link' : 'links'} across all plans
          </span>
        </div>
        <div>
          <strong>
            {report.open.length} of {report.threads.length}{' '}
            {report.threads.length === 1 ? 'thread' : 'threads'} unresolved
          </strong>
          <span>Open or partial · Intentional open endings excluded from unresolved work</span>
        </div>
        <div>
          <strong>
            {report.median === undefined
              ? 'No scene lengths'
              : report.median.toLocaleString() + ' median words'}
          </strong>
          <span>
            {report.median === undefined
              ? 'Add written scenes to compare lengths.'
              : report.minimum.toLocaleString() +
                '–' +
                report.maximum.toLocaleString() +
                ' words per written scene'}
          </span>
        </div>
      </div>
      <div className="insight-line">
        <label>
          Find an entry or plan
          <input
            type="search"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setLimit(12);
            }}
          />
        </label>
        {!report.gapsAvailable && (
          <small>Appearance gaps are unavailable with incomplete or ambiguous coverage.</small>
        )}
      </div>
      <div className="insight-grid">
        <div>
          <h4>POV and participation</h4>
          <p>Gaps count written scenes between consecutive POV or participant tags.</p>
          {!people.length && <p>No matching assignments.</p>}
          {people.slice(0, limit).map((p) => (
            <article key={p.id}>
              <button type="button" onClick={() => onOpenEntry(p.id)}>
                {p.name}
              </button>
              <div className="insight-line">
                <button type="button" onClick={() => setFilter('pov:' + p.id)}>
                  {p.pov.length} of {report.tagged} tagged POV scenes
                </button>
                <button type="button" onClick={() => setFilter('participant:' + p.id)}>
                  {p.participant.length} participation tags
                </button>
                <button type="button" onClick={() => setFilter('presence:' + p.id)}>
                  {p.scenes.length} appearances
                </button>
                {p.gap && (
                  <button type="button" onClick={() => setFilter('gap:' + p.id)}>
                    Longest gap · {p.gap.between} scenes
                  </button>
                )}
              </div>
            </article>
          ))}
        </div>
        <div>
          <h4>Plans and threads</h4>
          <p>Each linked scene counts once per plan. Other books are excluded.</p>
          {!tracks.length && <p>No matching plans.</p>}
          {tracks.slice(0, limit).map((t) => (
            <article key={t.track.id}>
              <button type="button" onClick={() => onOpenPlan(t.track.id)}>
                {t.track.title}
              </button>
              <small>
                {t.track.kind} · {t.track.state.replace(/_/g, ' ')}
              </small>
              <div className="insight-line">
                <button type="button" onClick={() => setFilter('track:' + t.track.id)}>
                  {t.scenes.length} of {total} written {total === 1 ? 'scene' : 'scenes'}
                </button>
                <span>
                  {t.planned.length} unwritten · {t.stale} unverified · {t.other} other-book links
                </span>
              </div>
            </article>
          ))}
        </div>
      </div>
      {(people.length > limit || tracks.length > limit) && (
        <button type="button" onClick={() => setLimit(limit + 12)}>
          Show more entries and plans
        </button>
      )}
      <h4>Scene lengths and sources</h4>
      <div className="insight-line">
        {Object.entries(groups).map(([id, [label]]) => (
          <button type="button" key={id} aria-pressed={filter === id} onClick={() => setFilter(id)}>
            {label}
          </button>
        ))}
      </div>
      <p role="status">
        {selected[0]} · {selected[1].length} {selected[1].length === 1 ? 'scene' : 'scenes'}
      </p>
      <SceneSources
        key={filter}
        cards={selected[1]}
        dirty={report.dirty}
        maximum={report.maximum}
        focusCard={filter===position?.filter?focusCard:undefined}
        onOpenScene={card=>onOpenScene(card,{filter})}
      />
    </section>
  );
}
