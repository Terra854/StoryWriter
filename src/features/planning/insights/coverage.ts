/** Author-traced counts from saved storyboard cards. No text mining or inferred character presence. */
import { ownedSceneReferences } from '../../editor/scene-time';
import type { Card, PlanningProps } from '../types';
import { sceneCatalog } from '../studio/model';

/** Lists retain the original card and index for navigation and gap calculations. */
export interface Appearance {
  id: string;
  name: string;
  pov: Card[];
  participant: Card[];
  scenes: Card[];
  gap?: { before: Card; after: Card; between: number };
  last?: number;
}

/** Separate unknown owners from genuinely unassigned roles. Duplicate participants in a
 * hand-edited source give a person at most one appearance per written scene. */
export function coverage({
  board,
  storyId,
  workspace,
  data,
  tabs,
}: Pick<PlanningProps, 'board' | 'storyId' | 'workspace' | 'data' | 'tabs'>) {
  const names = new Map(
    ownedSceneReferences(workspace.world_entries, workspace.project_id).map((e) => [e.id, e.name]),
  );
  const saved = board.cards.filter((c) => c.story_id === storyId);
  const written = saved.filter((c) => c.state === 'written' && c.index !== null);
  const planned = saved.filter((c) => c.state === 'planned' && c.index === null);
  const excluded = board.cards.length - written.length - planned.length;
  const versions = new Map(board.chapters.map((c) => [c.id, c.version]));
  const dirty = new Set(
    tabs
      .filter(
        (t) =>
          t.kind === 'manuscript' &&
          t.storyId === storyId &&
          t.documentId !== null &&
          (t.dirty || t.saving || t.pendingClose || versions.get(t.documentId) !== t.diskVersion),
      )
      .map((t) => t.documentId),
  );
  const people = new Map<string, Appearance>();
  const unassigned: Card[] = [],
    missing: Card[] = [],
    unlisted: Card[] = [];
  let tagged = 0,
    participation = 0;
  const gapsAvailable = !board.omissions.length && !excluded;
  written.forEach((card, index) => {
    const pov = card.plan.pov;
    const participants = new Set(card.plan.participants ?? []);
    if (!pov) unassigned.push(card);
    if (pov && names.has(pov)) tagged++;
    const present = new Set(participants);
    if (pov) present.add(pov);
    let invalid = false,
      listed = false;
    for (const id of present) {
      if (!names.has(id)) {
        invalid = true;
        continue;
      }
      const person: Appearance = people.get(id) ?? {
        id,
        name: names.get(id)!,
        pov: [],
        participant: [],
        scenes: [],
      };
      if (id === pov) person.pov.push(card);
      if (participants.has(id)) {
        person.participant.push(card);
        listed = true;
      }
      if (gapsAvailable && person.last !== undefined) {
        const between = index - person.last - 1;
        if (!person.gap || between > person.gap.between)
          person.gap = { before: written[person.last], after: card, between };
      }
      person.scenes.push(card);
      person.last = index;
      people.set(id, person);
    }
    if (invalid) missing.push(card);
    if (listed) participation++;
    else unlisted.push(card);
  });
  // Track links refer to saved owners even if there is a newer draft. Separately block open
  // actions for such drafts. Never substitute the former chapter or the same scene number.
  const catalog = sceneCatalog({ board, boards: {}, storyId, tabs: [] });
  const plotted = new Set<Card>();
  const tracks = data.tracks
    .filter((t) => t.story_id === storyId || t.story_ids.includes(storyId))
    .map((track) => {
      const sources = new Set<Card>(),
        future = new Set<Card>();
      let stale = 0,
        other = 0;
      for (const beat of track.beats)
        for (const link of beat.scenes) {
          if (link.story_id !== storyId) {
            other++;
            continue;
          }
          const { card } = catalog.resolve(link);
          if (!card) {
            stale++;
            continue;
          }
          if (card.state === 'planned') future.add(card);
          else if (card.state === 'written' && card.index !== null) {
            sources.add(card);
            if (track.kind === 'plot') plotted.add(card);
          } else stale++;
        }
      return { track, scenes: [...sources], planned: [...future], stale, other };
    });
  const threads = tracks.filter(({ track }) => track.kind === 'thread');
  const lengths = written.map((c) => c.words).sort((a, b) => a - b);
  const middle = Math.floor(lengths.length / 2);
  const median = lengths.length
    ? (lengths[middle] + lengths[Math.floor((lengths.length - 1) / 2)]) / 2
    : undefined;
  return {
    written,
    planned,
    excluded,
    dirty,
    tagged,
    unassigned,
    missing,
    unlisted,
    participation,
    people: [...people.values()].sort(
      (a, b) => b.scenes.length - a.scenes.length || a.name.localeCompare(b.name),
    ),
    gapsAvailable,
    tracks,
    threads,
    open: threads.filter(({ track }) => track.state === 'open' || track.state === 'partial'),
    plotted: [...plotted],
    unplotted: written.filter((c) => !plotted.has(c)),
    median,
    maximum: lengths[lengths.length - 1] ?? 0,
    minimum: lengths[0] ?? 0,
    stale: tracks.reduce((sum, t) => sum + t.stale, 0),
  };
}
