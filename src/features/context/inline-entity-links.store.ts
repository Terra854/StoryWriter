/** One occurrence resolver for CodeMirror, the choice panel and context suggestions. */
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import type { InlineEntityLink } from './inline-entity-links.types';

/** A missing owner or ambiguous alias intentionally has no automatic entry ID. */
export interface EntityMention {
  start: number;
  end: number;
  text: string;
  candidates: string[];
  entryId?: string;
  label: string;
  explicit: boolean;
  unresolved: boolean;
  replaceLinkId?: string;
}

/** Default Unicode lowercasing expands dotted I. Only the extra units need
 * mapping. Normalize sigma first to preserve the previous scalar semantics. */
function foldOriginal(text: string) {
  const folded = (text.includes('Σ') ? text.replace(/Σ/g, 'σ') : text).toLowerCase();
  const extra: number[] = [];
  if (folded.length !== text.length) {
    for (let i = text.indexOf('İ'); i !== -1; i = text.indexOf('İ', i + 1))
      extra.push(i + extra.length + 1);
  }
  /** Count expansion units at or before this folded UTF-16 position. */
  function original(at: number) {
    let low = 0,
      high = extra.length;
    while (low < high) {
      const mid = (low + high) >>> 1;
      if (extra[mid] <= at) low = mid + 1;
      else high = mid;
    }
    return at - low;
  }
  return { folded, original };
}

/** Immutable workspace snapshots own at most two projections, so a selection or
 * question can coexist with the active chapter without retaining a closed project. */
const projections = new WeakMap<
  WorkspaceWorldEntry[],
  Array<{
    text: string;
    links: InlineEntityLink[];
    result: EntityMention[];
  }>
>();

/** A diacritic attached to a letter is part of that word, including at astral boundaries. */
function wordAt(text: string, index: number): boolean {
  if (index < 0 || index >= text.length) return false;
  const start = index > 0 && /[\uDC00-\uDFFF]/.test(text[index]) ? index - 1 : index;
  return /[\p{L}\p{N}\p{M}_]/u.test(String.fromCodePoint(text.codePointAt(start)!));
}

/** Resolve a saved quotation against an unsaved draft. Never choose the first duplicate. */
function quoteStarts(text: string, link: InlineEntityLink) {
  if (!link.text) return [];
  const hits: number[] = [];
  let at = text.indexOf(link.text);
  while (at >= 0) {
    hits.push(at);
    at = text.indexOf(link.text, at + 1);
  }
  if (hits.length < 2 || !link.anchor) return hits;
  const { before, after } = link.anchor;
  const contextual = hits.filter(
    (start) =>
      text.slice(Math.max(0, start - before.length), start) === before &&
      text.startsWith(after, start + link.text.length),
  );
  return contextual.length === 1 ? contextual : hits;
}

/** Resolve exact author choices first, then select nonoverlapping longest labels.
 * A tie reserves its full span, so a contained shorter alias cannot silently win. */
export function resolveEntityMentions(
  text: string,
  entries: WorkspaceWorldEntry[],
  links: InlineEntityLink[] = [],
): EntityMention[] {
  if (!text || (!entries.length && !links.length)) return [];
  const recent = projections.get(entries) ?? [];
  const hit = recent.findIndex(
    (row) =>
      row.text === text &&
      row.links.length === links.length &&
      row.links.every((link, i) => link === links[i]),
  );
  if (hit >= 0) {
    if (hit > 0) recent.unshift(...recent.splice(hit, 1));
    return recent[0].result;
  }
  const { folded, original } = foldOriginal(text);
  const spans = new Map<string, { start: number; end: number; owners: Map<string, string> }>();
  const allowed = new Set(entries.map((entry) => entry.id));
  for (const entry of entries) {
    for (const raw of [entry.name, ...(entry.aliases ?? [])]) {
      const label = raw.trim();
      if (!label) continue;
      const needle = Array.from(label, (scalar) => scalar.toLowerCase()).join('');
      let index = folded.indexOf(needle);
      while (index >= 0) {
        const start = original(index);
        const end = original(index + needle.length - 1) + 1;
        if (!wordAt(text, start - 1) && !wordAt(text, end)) {
          const key = `${start}:${end}`;
          const span = spans.get(key) ?? { start, end, owners: new Map<string, string>() };
          if (!span.owners.has(entry.id)) span.owners.set(entry.id, label);
          spans.set(key, span);
        }
        index = folded.indexOf(needle, index + 1);
      }
    }
  }

  const result: EntityMention[] = [];
  // Keep occupancy linear for manuscripts with thousands of repeated names.
  const occupied = new Uint8Array(text.length);
  for (const link of links) {
    const hits = quoteStarts(text, link);
    for (const start of hits) {
      const end = start + link.text.length;
      const span = spans.get(`${start}:${end}`);
      const verified =
        hits.length === 1 && link.status === 'verified' && allowed.has(link.entry_id);
      result.push({
        start,
        end,
        text: link.text,
        label: link.text,
        candidates: [...(span?.owners.keys() ?? [])].sort(),
        entryId: verified ? link.entry_id : undefined,
        explicit: verified,
        unresolved: !verified,
        replaceLinkId: link.status === 'verified' ? undefined : link.id,
      });
      occupied.fill(1, start, end);
    }
  }
  const ordered = [...spans.values()].sort(
    (a, b) => b.end - b.start - (a.end - a.start) || a.start - b.start,
  );
  for (const { start, end, owners } of ordered) {
    if (occupied.subarray(start, end).includes(1)) continue;
    occupied.fill(1, start, end);
    const candidates = [...owners.keys()].sort();
    const entryId = candidates.length === 1 ? candidates[0] : undefined;
    const quote = text.slice(start, end);
    result.push({
      start,
      end,
      text: quote,
      candidates,
      entryId,
      label: entryId ? owners.get(entryId)! : quote,
      explicit: false,
      unresolved: false,
    });
  }
  result.sort((a, b) => a.start - b.start);
  recent.unshift({ text, links: links.slice(), result });
  recent.length = Math.min(recent.length, 2);
  projections.set(entries, recent);
  return result;
}

/** Only verified or unique mentions may open a peek card. The panel handles ambiguity. */
export function buildInlineEntityLinks(
  content: string,
  entries: WorkspaceWorldEntry[],
  documentId: string,
  links: InlineEntityLink[] = [],
): InlineEntityLink[] {
  return resolveEntityMentions(
    content,
    entries,
    links.filter((link) => link.document_id === documentId),
  ).flatMap((mention) =>
    mention.entryId
      ? [
          {
            id: `link_${documentId}_${mention.start}_${mention.entryId}`,
            document_id: documentId,
            entry_id: mention.entryId,
            range_start: mention.start,
            range_end: mention.end,
            text: mention.text,
          },
        ]
      : [],
  );
}
