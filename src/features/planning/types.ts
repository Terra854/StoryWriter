/** Shared private planning records and workspace callbacks. IDs are project-local and stable across reordering. */
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { SceneRequest } from '../editor/scene-change';
import type { ScenePlan } from '../editor/scene-plan';

/** Last known owner and caption are repair evidence, never a fallback identity. */
export interface SceneLink {
  story_id: string;
  chapter_id: string;
  scene_id: string;
  label: string;
}
/** A beat may span multiple scenes or precede all of its prose. */
export interface Beat {
  id: string;
  title: string;
  role: string;
  notes: string;
  state: 'planned' | 'observed';
  scenes: SceneLink[];
  requires: string[];
  related: string[];
}
/** Story-owned narrative intent. Additional stories are explicit for cross-book work. */
export interface Track {
  id: string;
  story_id: string;
  story_ids: string[];
  kind: 'plot' | 'arc' | 'thread' | 'framework';
  title: string;
  intent: string;
  state: 'open' | 'partial' | 'resolved' | 'deliberately_open' | 'abandoned';
  character_id: string | null;
  parent_id: string | null;
  beats: Beat[];
}
/** Supplement the existing authoritative logline without copying it. */
export interface Overview {
  story_id: string;
  themes: string;
  conflict: string;
  stakes: string;
  ending: string;
  alternatives: string;
}
/** Reader-visible text is separately written and explicitly released. Never derive it from plan captions. */
export interface Disclosure {
  id: string;
  at: SceneLink;
  text: string;
  entry_id: string | null;
  fact_id: string | null;
}
/** The first story is read first regardless of dates. */
export interface Series {
  id: string;
  title: string;
  story_ids: string[];
  disclosures: Disclosure[];
}
/** Only private authored records travel through planning storage. */
export interface PlanData {
  overviews: Overview[];
  tracks: Track[];
  series: Series[];
}
/** Minimal authored and measured metadata for one scene. Null ID means no stable record yet. */
export interface Card {
  start?: number | null;
  end?: number | null;
  story_id: string;
  chapter_id: string;
  chapter_title: string;
  version: string;
  scene_id: string | null;
  index: number | null;
  label: string;
  plan: ScenePlan;
  words: number;
  state: 'written' | 'planned' | 'detached' | 'ambiguous';
}
/** Returned in manuscript order. Omissions must remain visible wherever counts or links are shown. */
export interface BoardData {
  cards: Card[];
  chapters: { id: string; title: string; version: string }[];
  omissions: string[];
}
/** A single mounted private workspace owns one checked snapshot and shares mutation state. */
export interface PlanningProps {
  workspace: ProjectWorkspace;
  storyId: string;
  tabs: OpenDocumentTab[];
  data: PlanData;
  version: string;
  busy: boolean;
  board: BoardData;
  boards: Record<string, BoardData>;
  focusId?: string;
  /** Only the workspace may supply a checked, session-local return position. */
  position?: import('./navigation').PlanningPosition;
  focusCard?: Card;
  save: (data: PlanData) => Promise<boolean>;
  refresh: () => void;
  onOpenScene: (card: Card, position?: import('./navigation').PlanningPosition) => void;
  onOpenEntry: (entryId: string, factId?: string) => void;
  onOpenPlan: (id: string) => void;
  onTask: (track: Track, beat?: Beat) => void;
  onPublish: (request: SceneRequest, token: string) => Promise<void>;
  onOpen: (anchor: import('../search/story-memory.types').EvidenceAnchor) => Promise<boolean>;
  onAdvice: (text: string, recheck: () => Promise<boolean>) => void;
  onEditing?: (active: boolean) => void;
  onReaderMode?: (active: boolean) => void;
}
