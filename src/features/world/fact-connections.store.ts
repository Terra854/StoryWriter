/** Validate author-entered links and bind cause selections to their reviewed source versions. */
import type {
  FactStoryContext,
  WorldEntryDetails,
  WorldEntryFactDraft,
} from './edit-world-entries.types';
import { earlier, validOrder } from './chronology';
import type { reviewWorldFact } from './edit-world-entries.api';

/** A context save always replaces all three lists, including deliberately removed links. */
export type ContextChange = Extract<Parameters<typeof reviewWorldFact>[3], { action: 'context' }>;

/** Cache the reviewed facts without retaining a full workspace and prose per linked entry. */
export type CauseSource = Pick<
  WorldEntryDetails,
  'entry' | 'facts' | 'disk_version' | 'assessments'
>;
/** Separate an unavailable external cause from a target that has not been loaded yet. */
export type CauseSources = Map<string, CauseSource | string>;

/** Never offer two world entries with the same identity or silently resolve an ambiguous name. */
export function entryLabels(details: WorldEntryDetails) {
  const entries = new Map<string, string>();
  const counts = new Map<string, number>();
  const ambiguous = new Set<string>();
  for (const entry of details.workspace.world_entries ?? []) {
    if (entry.project_id !== details.entry.project_id) continue;
    if (entries.has(entry.id)) ambiguous.add(entry.id);
    entries.set(entry.id, entry.name);
  }
  entries.set(details.entry.id, details.entry.name);
  for (const id of ambiguous) entries.delete(id);
  for (const name of entries.values()) counts.set(name, (counts.get(name) ?? 0) + 1);
  for (const [id, name] of entries) {
    if (counts.get(name)! > 1) entries.set(id, name + ' · ' + id);
  }
  return entries;
}

/** Unknown or malformed extra fields on hand-edited files must never crash the fact list or
 * be silently cleared by opening the editor. Legacy facts have no lists. */
export function readConnections(fact: WorldEntryFactDraft): FactStoryContext | null {
  const source = fact.story_context;
  if (
    source !== undefined &&
    (!source ||
      typeof source !== 'object' ||
      Array.isArray(source) ||
      Object.keys(source).some((key) => !['known_by', 'relationships', 'caused_by'].includes(key)))
  )
    return null;
  const known_by = source?.known_by ?? [];
  const relationships = source?.relationships ?? [];
  const caused_by = source?.caused_by ?? [];
  if (
    ![known_by, relationships, caused_by].every((list) => Array.isArray(list) && list.length <= 64)
  )
    return null;
  if (
    known_by.some(
      (r) =>
        typeof r?.entry_id !== 'string' ||
        !Number.isInteger(r.learned_year) ||
        !validOrder(r.learned_order),
    ) ||
    relationships.some((r) => typeof r?.entry_id !== 'string' || typeof r.label !== 'string') ||
    caused_by.some((r) => typeof r?.entry_id !== 'string' || typeof r.fact_id !== 'string')
  )
    return null;
  return { known_by, relationships, caused_by };
}

/** Offer only uniquely identified, author-approved causes, never the effect itself. */
export function causeCandidates(owner: string, fact: WorldEntryFactDraft, target: CauseSource) {
  const seen = new Set<string>();
  const duplicate = new Set<string>();
  for (const row of target.facts) {
    if (!row.id) continue;
    if (seen.has(row.id)) duplicate.add(row.id);
    seen.add(row.id);
  }
  return target.facts.filter(
    (row, index) =>
      row.id &&
      !duplicate.has(row.id) &&
      !['invalid', 'disputed'].includes(target.assessments?.[index]?.classification ?? '') &&
      (row.status === 'accepted' || row.status === 'canon') &&
      (target.entry.id !== owner || row.id !== fact.id) &&
      !earlier(fact.valid_from, fact.valid_from_order, row.valid_from, row.valid_from_order),
  );
}

/** Native checks also reject cycles, concurrent edits and superseded facts under the write lock. */
export function reviewConnections(
  owner: string,
  fact: WorldEntryFactDraft,
  draft: FactStoryContext,
  entries: Map<string, string>,
  sources: CauseSources,
): ContextChange | string {
  if (!fact.id) return 'Refresh this fact before editing.';
  const versions = new Map<string, string>();
  const characters = new Set<string>();
  const relations = new Set<string>();
  const causes = new Set<string>();
  for (const row of draft.known_by) {
    if (!entries.has(row.entry_id)) return 'Choose a character for each year.';
    if (characters.has(row.entry_id)) return 'List each character once.';
    characters.add(row.entry_id);
    if (
      !Number.isInteger(row.learned_year) ||
      row.learned_year < -2147483648 ||
      row.learned_year > 2147483647
    )
      return 'Enter a whole year for each character.';
    if (!validOrder(row.learned_order)) return 'Enter a whole learning order from 0 to 2147483647.';
    if (fact.valid_from != null && row.learned_year < fact.valid_from)
      return 'A character cannot learn the fact before its start year.';
    if (earlier(row.learned_year, row.learned_order, fact.valid_from, fact.valid_from_order))
      return 'A character cannot learn the fact before its starting order.';
  }
  const relationships = draft.relationships.map((row) => ({ ...row, label: row.label.trim() }));
  for (const row of relationships) {
    if (!entries.has(row.entry_id) || row.entry_id === owner)
      return 'Choose another entry for each relationship.';
    if (relations.has(row.entry_id)) return 'List each related entry once.';
    relations.add(row.entry_id);
    if (!row.label || Array.from(row.label).length > 120 || /\p{Cc}/u.test(row.label))
      return 'Name each relationship using 1 to 120 characters without controls.';
  }
  for (const row of draft.caused_by) {
    if (!entries.has(row.entry_id)) return 'Choose an entry for each cause.';
    const source = sources.get(row.entry_id);
    if (!source || typeof source === 'string' || !source.disk_version)
      return 'Read each cause before continuing.';
    const key = JSON.stringify([row.entry_id, row.fact_id]);
    if (causes.has(key)) return 'List each cause once.';
    causes.add(key);
    if (!causeCandidates(owner, fact, source).some((candidate) => candidate.id === row.fact_id))
      return 'Choose an accepted cause that does not start after this fact.';
    if (row.entry_id !== owner) versions.set(row.entry_id, source.disk_version);
  }
  return {
    action: 'context',
    fact_id: fact.id,
    story_context: { known_by: draft.known_by, relationships, caused_by: draft.caused_by },
    cause_versions: Object.fromEntries(versions),
  };
}
