/** Stable planning identities and non-destructive checks for changes to a private draft. */
import type { Beat, Card, PlanningProps, SceneLink, Track } from '../types';

/** Author choices remain independent of scene counts and inferred manuscript cues. */
export const states: Record<Track['state'], string> = {
  open: 'Open',
  partial: 'Partial',
  resolved: 'Resolved',
  deliberately_open: 'Deliberately open',
  abandoned: 'Abandoned',
};

/** Titles, actions and filters share the same names across the studio. */
export const kinds: Record<Track['kind'], string> = {
  plot: 'Plot',
  arc: 'Arc',
  thread: 'Thread',
  framework: 'Framework',
};

/** A fresh ID at creation lets two unsaved beats refer to each other before reordering. */
export function newBeat(title = ''): Beat {
  return {
    id: globalThis.crypto.randomUUID(),
    title,
    role: '',
    notes: '',
    state: 'planned',
    requires: [],
    related: [],
    scenes: [],
  };
}

/** Empty drafts have no implied character, dependencies, inferred decisions or scene owners. */
export function newTrack(story_id: string, kind: Track['kind']): Track {
  return {
    id: globalThis.crypto.randomUUID(),
    story_id,
    story_ids: [],
    title: '',
    kind,
    intent: '',
    state: 'open',
    character_id: null,
    parent_id: null,
    beats: [],
  };
}

/** Verified moves may change chapter ID. The scene's story and durable ID remain authoritative. */
export function sceneKey(story: string, scene: string) {
  return JSON.stringify([story, scene]);
}

/** Duplicate, unverified and dirty cards are never actionable, even at a familiar position. */
export function sceneCatalog({
  boards,
  board,
  storyId,
  tabs,
}: Pick<PlanningProps, 'boards' | 'board' | 'storyId' | 'tabs'>) {
  const all = { ...boards, [storyId]: board };
  const cards = new Map<string, Card | null>();
  const dirty = new Map(
    tabs
      .filter((t) => t.kind === 'manuscript')
      .map((t) => [JSON.stringify([t.storyId, t.documentId]), t]),
  );
  for (const [owner, source] of Object.entries(all)) {
    for (const card of source.cards) {
      if (!card.scene_id || card.story_id !== owner) continue;
      const key = sceneKey(owner, card.scene_id);
      cards.set(key, cards.has(key) ? null : card);
    }
  }
  /** A changed open draft is outside the saved board's verified navigation context. */
  function resolve(link: Pick<SceneLink, 'story_id' | 'scene_id'>) {
    const card = cards.get(sceneKey(link.story_id, link.scene_id));
    if (card === null || card?.state === 'ambiguous')
      return { reason: 'Ambiguous scene', card: null };
    if (!card) return { reason: 'Missing or unavailable scene', card: null };
    if (card.state === 'detached') return { reason: 'Detached scene', card: null };
    const tab = dirty.get(JSON.stringify([card.story_id, card.chapter_id]));
    if (tab && (tab.dirty || tab.saving || tab.pendingClose || tab.diskVersion !== card.version))
      return { reason: 'Save the chapter and refresh', card: null };
    return { reason: '', card };
  }
  return { cards, resolve, all };
}

/** The card index is built once per workspace snapshot, never once per beat. */
export type Catalog = ReturnType<typeof sceneCatalog>;

/** Walk children once so even a deeply nested plot cannot become its own ancestor. */
export function parentOptions(tracks: Track[], id: string, storyId: string) {
  const children = new Map<string, string[]>();
  for (const item of tracks) {
    if (!item.parent_id) continue;
    const ids = children.get(item.parent_id) ?? [];
    ids.push(item.id);
    children.set(item.parent_id, ids);
  }
  const blocked = new Set([id]);
  for (const next of blocked) {
    for (const child of children.get(next) ?? []) blocked.add(child);
  }
  return tracks.filter((t) => t.kind === 'plot' && t.story_id === storyId && !blocked.has(t.id));
}

/** Walk prerequisite edges only. Related beats may form reciprocal thematic links. */
export function wouldCycle(tracks: Track[], draft: Track, beatId: string, candidate: string) {
  const beats = new Map(
    [...tracks.filter((t) => t.id !== draft.id), draft].flatMap((t) =>
      t.beats.map((b) => [b.id, b] as const),
    ),
  );
  const stack = [candidate];
  const seen = new Set<string>();
  while (stack.length) {
    const id = stack.pop()!;
    if (id === beatId) return true;
    if (!seen.has(id)) {
      seen.add(id);
      stack.push(...(beats.get(id)?.requires ?? []));
    }
  }
  return false;
}

/** Deletion never cascades silently to another author's beat or a dependent subplot. */
export function referencedBy(tracks: Track[], track: Track, beat?: Beat) {
  const ids = new Set(beat ? [beat.id] : track.beats.map((b) => b.id));
  const other = tracks.filter((t) => t.id !== track.id);
  if (beat) other.push(track);
  return other.find(
    (t) =>
      (!beat && t.parent_id === track.id) ||
      t.beats.some(
        (b) => b.id !== beat?.id && [...b.requires, ...b.related].some((id) => ids.has(id)),
      ),
  );
}

/** Built-ins are inert labels. Every application copies selected steps into independent beats. */
export const templates = {
  three: {
    label: 'Three-act',
    names: ['Act I · Setup', 'Act II · Confrontation', 'Act III · Resolution'],
  },
  journey: {
    label: 'Journey',
    names: [
      'Ordinary world',
      'Call to adventure',
      'Refusal',
      'Meeting a mentor',
      'Crossing the threshold',
      'Tests and allies',
      'Approach',
      'Ordeal',
      'Reward',
      'Road back',
      'Transformation',
      'Return',
    ],
  },
  seven: {
    label: 'Seven-point',
    names: [
      'Hook',
      'First plot turn',
      'First pinch',
      'Midpoint',
      'Second pinch',
      'Second plot turn',
      'Resolution',
    ],
  },
  custom: { label: 'Custom', names: [] },
};
/** The existing story logline remains the sole working premise. */
export const overviewFields = {
  conflict: 'Central conflict',
  stakes: 'Stakes',
  themes: 'Themes',
  ending: 'Intended ending',
  alternatives: 'Alternatives',
};
