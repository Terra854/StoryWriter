/** Reader research is an allowlist of authored releases. Never search private fields and redact afterwards. */
import { invokeCommand } from '../../../shared/api/tauriClient';
import { readWorldEntry } from '../../world/edit-world-entries.api';
import type {
  BoardData,
  Card,
  Disclosure,
  PlanData,
  PlanningProps,
  SceneLink,
  Series,
} from '../types';

/** Private positions are used only to resolve the cutoff. Their captions never enter the projection. */
export interface Position {
  card: Card;
  label: string;
  book: number;
  chapter: number;
}
interface Catalog {
  positions: Position[];
  locations: Map<string, number>;
  blocked: boolean;
}
/** Only these two fields may appear in a reader result. The label is a generated number. */
export interface ReaderRow {
  where: string;
  text: string;
}

/** Never match chapter-local IDs by themselves. A moved scene requires an explicit release review. */
export function linkKey(at: Pick<SceneLink, 'story_id' | 'chapter_id' | 'scene_id'>) {
  return JSON.stringify([at.story_id, at.chapter_id, at.scene_id]);
}

/** Retain valid choices for repair in the author view, even when reading would be unsafe. */
export function readerChoices(props: PlanningProps, series: Series): Catalog {
  const { workspace, boards, tabs } = props;
  const policies = new Set(series.story_ids);
  const positions: Position[] = [];
  const locations = new Map<string, number>();
  let blocked =
    !policies.size ||
    policies.size !== series.story_ids.length ||
    tabs.some(
      (t) =>
        t.kind === 'manuscript' &&
        !!t.storyId &&
        policies.has(t.storyId) &&
        (t.dirty || t.saving || t.pendingClose),
    );
  const documents = new Map<string, Set<string>>();
  for (const doc of workspace.documents) {
    if (!policies.has(doc.story_id)) continue;
    const chapterIds = documents.get(doc.story_id) ?? new Set<string>();
    if (chapterIds.has(doc.id)) blocked = true;
    chapterIds.add(doc.id);
    documents.set(doc.story_id, chapterIds);
  }
  series.story_ids.forEach((story, book) => {
    const owners = workspace.stories.filter((s) => s.id === story);
    const board = boards[story];
    if (owners.length !== 1 || owners[0].project_id !== workspace.project_id || !board?.chapters) {
      blocked = true;
      return;
    }
    if (board.omissions.length || board.chapters.length !== (documents.get(story)?.size ?? 0))
      blocked = true;
    const chapters = new Map(
      board.chapters.map((chapter, i) => [chapter.id, { version: chapter.version, index: i }]),
    );
    if (
      chapters.size !== board.chapters.length ||
      board.chapters.some((c) => !documents.get(story)?.has(c.id) || !c.version)
    )
      blocked = true;
    // A clean-looking open buffer from an older disk baseline cannot establish current order.
    if (
      tabs.some(
        (t) =>
          t.kind === 'manuscript' &&
          t.storyId === story &&
          (!t.documentId ||
            !t.diskVersion ||
            chapters.get(t.documentId)?.version !== t.diskVersion),
      )
    )
      blocked = true;
    const counts = new Map<string, number>();
    for (const card of board.cards)
      if (card.scene_id) counts.set(card.scene_id, (counts.get(card.scene_id) ?? 0) + 1);
    let previous = -1,
      lastIndex = -1;
    for (const card of board.cards) {
      const chapter = chapters.get(card.chapter_id);
      if (
        card.story_id !== story ||
        !chapter ||
        card.version !== chapter.version ||
        card.state === 'ambiguous'
      ) {
        blocked = true;
        continue;
      }
      if (card.state !== 'written') continue;
      if (
        card.index === null ||
        !Number.isSafeInteger(card.index) ||
        card.index < 0 ||
        chapter.index < previous ||
        (chapter.index === previous ? card.index !== lastIndex + 1 : card.index !== 0)
      ) {
        blocked = true;
        continue;
      }
      previous = chapter.index;
      lastIndex = card.index;
      if (!card.scene_id) continue;
      if (counts.get(card.scene_id) !== 1) {
        blocked = true;
        continue;
      }
      locations.set(linkKey({ ...card, scene_id: card.scene_id }), positions.length);
      positions.push({
        card,
        book,
        chapter: chapter.index,
        label:
          'Book ' +
          (book + 1) +
          ' · Chapter ' +
          (chapter.index + 1) +
          ' · Scene ' +
          (card.index + 1),
      });
    }
  });
  const ids = new Set<string>();
  for (const item of series.disclosures) {
    if (
      !item.id ||
      ids.has(item.id) ||
      !item.text.trim() ||
      !locations.has(linkKey(item.at)) ||
      (item.entry_id == null) !== (item.fact_id == null) ||
      item.entry_id === '' ||
      item.fact_id === ''
    )
      blocked = true;
    ids.add(item.id);
  }
  return { positions, locations, blocked };
}

/** Select on publication position first. Neither a date nor a POV grants a reader permission. */
function permitted(series: Series, catalog: Catalog, cutoff: number) {
  if (catalog.blocked || !Number.isInteger(cutoff) || !catalog.positions[cutoff]) return [];
  const result: { item: Disclosure; order: number }[] = [];
  for (const item of series.disclosures) {
    const order = catalog.locations.get(linkKey(item.at));
    if (order !== undefined && order <= cutoff) result.push({ item, order });
  }
  return result.sort((a, b) => a.order - b.order);
}

/** Emit explicitly released wording only. Never merge adjacent disclosures into a search window. */
export function releasedRows(series: Series, catalog: Catalog, cutoff: number): ReaderRow[] {
  return permitted(series, catalog, cutoff).map(({ item, order }) => ({
    where: catalog.positions[order].label,
    text: item.text,
  }));
}

/** The owner-qualified fact may support a disclosure. Its predicate, value and title stay private. */
export async function eligibleFacts(
  props: Pick<PlanningProps, 'workspace' | 'tabs'>,
  entryId: string,
) {
  const { workspace, tabs } = props;
  const owners = (workspace.world_entries ?? []).filter((e) => e.id === entryId);
  if (
    owners.length !== 1 ||
    owners[0].project_id !== workspace.project_id ||
    tabs.some(
      (t) =>
        t.kind === 'worldEntry' && t.entryId === entryId && (t.dirty || t.saving || t.pendingClose),
    )
  )
    throw new Error('Check the saved entry.');
  const record = await readWorldEntry(workspace.root_path, entryId, undefined, workspace);
  if (
    !record.disk_version ||
    record.entry.id !== entryId ||
    record.entry.project_id !== workspace.project_id ||
    record.workspace.project_id !== workspace.project_id ||
    !workspace.resolved_root ||
    record.workspace.resolved_root !== workspace.resolved_root
  )
    throw new Error('Check the project owner.');
  const seen = new Set<string>(),
    duplicates = new Set<string>();
  for (const f of record.facts) {
    if (!f.id) continue;
    if (seen.has(f.id)) duplicates.add(f.id);
    seen.add(f.id);
  }
  const facts = record.facts.filter(
    (f, index) =>
      f.id &&
      !duplicates.has(f.id) &&
      (f.status === 'accepted' || f.status === 'canon') &&
      record.assessments?.[index]?.eligible &&
      record.assessments[index].classification === 'accepted',
  );
  return { facts, version: record.disk_version };
}

/** The spelling of private captions is irrelevant. Binding versions and ordered IDs catch moves and edits. */
export function boardStamp(board: BoardData) {
  return JSON.stringify([
    board.chapters.map((c) => [c.id, c.version]),
    board.omissions.length,
    board.cards.map((c) => [c.story_id, c.chapter_id, c.version, c.scene_id, c.index, c.state]),
  ]);
}

/** Bind the result to the exact approved order, explicit location and authored release text. */
function publication(series: Series) {
  return JSON.stringify([
    series.story_ids,
    series.disclosures.map((d) => [d.id, linkKey(d.at), d.text, d.entry_id, d.fact_id]),
  ]);
}

/** Check the plan on both sides of source reads. A failed check never returns a partial projection. */
export async function verifyReader(
  props: PlanningProps,
  series: Series,
  cutoff: number,
  current: () => boolean = () => true,
) {
  const { workspace, boards, version } = props;
  const changed = () => new Error('The reading order or one of its sources changed.');
  const check = () => {
    if (!current()) throw changed();
  };
  const catalog = readerChoices(props, series);
  if (!workspace.resolved_root || catalog.blocked || !catalog.positions[cutoff] || props.busy)
    throw changed();
  const checkPlan = async () => {
    check();
    const saved = await invokeCommand<{ version: string; data: PlanData }>('read_planning', {
      owner: {
        project_path: workspace.root_path,
        resolved_root: workspace.resolved_root,
        project_id: workspace.project_id,
      },
    });
    check();
    const found = saved.data.series.filter((s) => s.id === series.id);
    if (
      saved.version !== version ||
      found.length !== 1 ||
      publication(found[0]) !== publication(series)
    )
      throw changed();
  };
  await checkPlan();
  for (const story of series.story_ids) {
    check();
    const board = await invokeCommand<BoardData>('read_storyboard', {
      path: workspace.root_path,
      project: workspace.project_id,
      resolvedRoot: workspace.resolved_root,
      story,
    });
    check();
    if (boardStamp(boards[story]) !== boardStamp(board)) throw changed();
  }
  const needed = new Map<string, Set<string>>();
  for (const { item } of permitted(series, catalog, cutoff)) {
    if (!item.entry_id || !item.fact_id) continue;
    const ids = needed.get(item.entry_id) ?? new Set<string>();
    ids.add(item.fact_id);
    needed.set(item.entry_id, ids);
  }
  const versions: string[] = [];
  for (const [id, ids] of needed) {
    check();
    const evidence = await eligibleFacts(props, id);
    const allowed = new Set(evidence.facts.map((f) => f.id));
    if ([...ids].some((fact) => !allowed.has(fact))) throw changed();
    versions.push(evidence.version);
  }
  await checkPlan();
  return { rows: releasedRows(series, catalog, cutoff), versions };
}
