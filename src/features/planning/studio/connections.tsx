/** Link beats to verified scenes or other beats without confusing prose order with causality. */
import { useState } from 'react';
import type { Beat, Card, PlanningProps, SceneLink, Track } from '../types';
import { sceneKey, wouldCycle, type Catalog } from './model';

/** Existing links survive moves and reveal stale captions only as evidence for repair. */
export function SceneLinks({
  beat,
  catalog,
  props,
  change,
  trackId,
}: {
  beat: Beat;
  catalog: Catalog;
  props: PlanningProps;
  change?: (scenes: SceneLink[]) => void;
  trackId?: string;
}) {
  return (
    <>
      {beat.scenes.map((link, index) => {
        const { card, reason } = catalog.resolve(link);
        const story =
          props.workspace.stories.find((s) => s.id === link.story_id)?.name ?? link.story_id;
        const label = card?.label || link.label || link.scene_id;
        return (
          <div key={sceneKey(link.story_id, link.scene_id)} className="studio-line">
            <span>
              {story} · {card?.chapter_title ?? link.chapter_id} · {label}
            </span>
            {card ? (
              <>
                <small>
                  {card.state === 'planned' ? 'Unwritten' : 'Written'}
                  {card.chapter_id !== link.chapter_id && ` · Moved from ${link.chapter_id}`}
                </small>
                {!change && card.state === 'written' && (
                  <button
                    type="button"
                    aria-label={`Open ${label}`}
                    onClick={() => props.onOpenScene(card, { trackId, beatId: beat.id })}
                  >
                    Open
                  </button>
                )}
              </>
            ) : (
              <strong role="status">{reason} · Check this link</strong>
            )}
            {change && (
              <button
                type="button"
                aria-label={`Unlink ${label}`}
                onClick={() => change(beat.scenes.filter((_, i) => i !== index))}
              >
                Unlink
              </button>
            )}
          </div>
        );
      })}
    </>
  );
}

/** Identical captions can exceed a search window. Paging keeps every match keyboard-accessible. */
function MoreChoices({
  offset,
  more,
  move,
  name,
}: {
  offset: number;
  more: boolean;
  move: (value: number) => void;
  name: string;
}) {
  if (!offset && !more) return null;
  return (
    <div className="studio-line">
      <button type="button" disabled={!offset} onClick={() => move(offset - 80)}>
        Previous {name}
      </button>
      <small>Page {offset / 80 + 1}</small>
      <button type="button" disabled={!more} onClick={() => move(offset + 80)}>
        Next {name}
      </button>
    </div>
  );
}

/** Only the active editor renders scene options. Bound the list even for a long series. */
function ScenePicker({ track, beat, catalog, props, update }: ConnectionsProps) {
  const [query, setQuery] = useState('');
  const [selected, setSelected] = useState('');
  const [offset, setOffset] = useState(0);
  const books = new Set([track.story_id, ...track.story_ids]);
  const storyNames = new Map(props.workspace.stories.map((s) => [s.id, s.name]));
  const linked = new Set(beat.scenes.map((s) => sceneKey(s.story_id, s.scene_id)));
  const options: { card: Card; key: string; caption: string }[] = [];
  let matched = 0;
  for (const [key, card] of catalog.cards) {
    if (
      !card?.scene_id ||
      !books.has(card.story_id) ||
      linked.has(key) ||
      !catalog.resolve({ story_id: card.story_id, scene_id: card.scene_id }).card
    )
      continue;
    const caption = [
      storyNames.get(card.story_id),
      card.chapter_title,
      card.index === null ? 'Unwritten' : `Scene ${card.index + 1}`,
      card.label,
    ]
      .filter(Boolean)
      .join(' · ');
    if (caption.toLowerCase().includes(query.trim().toLowerCase()) && matched++ >= offset)
      options.push({ card, key, caption });
    if (options.length > 80) break;
  }
  const chosen = options.slice(0, 80).find((item) => item.key === selected)?.card;
  const incomplete = [...books].some((id) => !catalog.all[id] || catalog.all[id].omissions.length);
  return (
    <fieldset>
      <legend>Scenes</legend>
      <SceneLinks {...{ beat, catalog, props }} change={(scenes) => update({ ...beat, scenes })} />
      <p>
        Link a written or unwritten scene. In Storyboard, give untracked scenes a stable identity
        first.
      </p>
      {incomplete && (
        <p role="status">Some chapters are unavailable. Unverified scenes cannot be linked.</p>
      )}
      <label>
        Find a scene
        <input
          type="search"
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setSelected('');
            setOffset(0);
          }}
        />
      </label>
      <label>
        Scene
        <select value={chosen ? selected : ''} onChange={(e) => setSelected(e.target.value)}>
          <option value="">Choose a scene</option>
          {options.slice(0, 80).map((item) => (
            <option key={item.key} value={item.key}>
              {item.caption}
            </option>
          ))}
        </select>
      </label>
      <MoreChoices
        name="scenes"
        offset={offset}
        more={options.length > 80}
        move={(value) => {
          setOffset(value);
          setSelected('');
        }}
      />
      <div className="studio-line">
        <button
          type="button"
          disabled={!chosen}
          onClick={() => {
            if (!chosen?.scene_id) return;
            update({
              ...beat,
              scenes: [
                ...beat.scenes,
                {
                  story_id: chosen.story_id,
                  chapter_id: chosen.chapter_id,
                  scene_id: chosen.scene_id,
                  label: Array.from(chosen.label).slice(0, 200).join(''),
                },
              ],
            });
            setSelected('');
          }}
        >
          Link scene
        </button>
      </div>
    </fieldset>
  );
}

/** Each editor patches its own beat in the unsaved track. */
interface ConnectionsProps {
  track: Track;
  beat: Beat;
  catalog: Catalog;
  props: PlanningProps;
  update: (beat: Beat) => void;
}

/** Require a deliberate distinction between prerequisites and optional thematic associations. */
export function Connections(params: ConnectionsProps) {
  const { track, beat, props, update } = params;
  const [kind, setKind] = useState<'requires' | 'related'>('requires');
  const [selected, setSelected] = useState('');
  const [offset, setOffset] = useState(0);
  const [query, setQuery] = useState('');
  const tracks = [track, ...props.data.tracks.filter((t) => t.id !== track.id)];
  const names = new Map(props.workspace.stories.map((s) => [s.id, s.name]));
  const linked = new Set(beat[kind]);
  const choices = new Map<string, string>();
  for (const item of tracks) {
    for (const candidate of item.beats) {
      if (candidate.id === beat.id) continue;
      choices.set(
        candidate.id,
        [
          names.get(item.story_id) ?? item.story_id,
          item.title || 'This draft',
          candidate.title || 'Untitled beat',
        ].join(' · '),
      );
    }
  }
  const options = [...choices]
    .filter(
      ([id, title]) => !linked.has(id) && title.toLowerCase().includes(query.trim().toLowerCase()),
    )
    .slice(offset, offset + 81);
  const eligible = options.slice(0, 80).some(([id]) => id === selected);
  const cycle =
    eligible && kind === 'requires' && wouldCycle(props.data.tracks, track, beat.id, selected);
  return (
    <>
      <ScenePicker {...params} />
      <fieldset>
        <legend>Beat connections</legend>
        {(['requires', 'related'] as const).map((edge) =>
          beat[edge].map((id) => (
            <div key={edge + id} className="studio-line">
              <span>
                {edge === 'requires' ? 'Requires' : 'Related to'} ·{' '}
                {choices.get(id) ?? 'Missing beat'}
              </span>
              <button
                type="button"
                aria-label={`Remove ${edge} ${choices.get(id)}`}
                onClick={() =>
                  update({ ...beat, [edge]: beat[edge].filter((link) => link !== id) })
                }
              >
                Remove
              </button>
            </div>
          )),
        )}
        <label>
          Connection type
          <select
            value={kind}
            onChange={(e) => {
              setKind(e.target.value as typeof kind);
              setSelected('');
              setOffset(0);
            }}
          >
            <option value="requires">Requires first</option>
            <option value="related">Thematic link</option>
          </select>
        </label>
        <label>
          Find another beat
          <input
            type="search"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setSelected('');
              setOffset(0);
            }}
          />
        </label>
        <label>
          Other beat
          <select value={eligible ? selected : ''} onChange={(e) => setSelected(e.target.value)}>
            <option value="">Choose a beat</option>
            {options.slice(0, 80).map(([id, label]) => (
              <option key={id} value={id}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <MoreChoices
          name="connections"
          offset={offset}
          more={options.length > 80}
          move={(value) => {
            setOffset(value);
            setSelected('');
          }}
        />
        {cycle && (
          <p role="alert">
            This prerequisite would create a cycle. Choose another beat or a thematic link.
          </p>
        )}
        <div className="studio-line">
          <button
            type="button"
            disabled={!eligible || cycle}
            onClick={() => {
              update({ ...beat, [kind]: [...beat[kind], selected] });
              setSelected('');
            }}
          >
            Connect beats
          </button>
        </div>
      </fieldset>
    </>
  );
}
