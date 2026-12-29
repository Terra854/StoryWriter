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
    spans: EntityMention[];
  }>
>();

/** Labels and their folded keys stay immutable for the lifetime of a workspace snapshot. */
interface AliasIndex {
  labels: Array<{ owner: string; label: string; needle: string }>;
  width: number;
  multiline: boolean;
}

const catalogs = new WeakMap<WorkspaceWorldEntry[], AliasIndex>();

/** Remember which exact source was verified without including private prose in any IPC payload. */
const savedSources = new WeakMap<InlineEntityLink, string>();
const snapshots = new WeakMap<InlineEntityLink[], { text: string; links: InlineEntityLink[] }>();
const noLinks: InlineEntityLink[] = [];

/** Share one immutable set of bindings across the editor, context panel and suggestions. */
export function linksForSource(
  links: InlineEntityLink[] | undefined,
  text: string,
): InlineEntityLink[] {
  if (!links?.length) return links ?? noLinks;
  const previous = snapshots.get(links);
  if (previous?.text === text) return previous.links;
  const copy = links.map((link) => ({ ...link }));
  for (const link of copy) savedSources.set(link, text);
  snapshots.set(links, { text, links: copy });
  return copy;
}

/** Fold each alias once per catalog, preserving declaration order for duplicate labels. */
function catalog(entries: WorkspaceWorldEntry[]): AliasIndex {
  const prior = catalogs.get(entries);
  if (prior) return prior;
  const index: AliasIndex = { labels: [], width: 0, multiline: false };
  for (const entry of entries) {
    for (const raw of [entry.name, ...(entry.aliases ?? [])]) {
      const label = raw.trim();
      if (!label) continue;
      const needle = Array.from(label, (scalar) => scalar.toLowerCase()).join('');
      index.width = Math.max(index.width, needle.length);
      index.labels.push({ owner: entry.id, label, needle });
      if (/[\r\n]/.test(label)) index.multiline = true;
    }
  }
  catalogs.set(entries, index);
  return index;
}

/** Explicit quotes can be ambiguous anywhere in the source, including outside the viewport.
 * A label spanning a line break can also change longest-match decisions across lines. */
export function lineLocalMentions(entries: WorkspaceWorldEntry[], links: InlineEntityLink[]) {
  return links.length === 0 && !catalog(entries).multiline;
}

/** A diacritic attached to a letter is part of that word, including at astral boundaries. */
function wordAt(text: string, index: number): boolean {
  if (index < 0 || index >= text.length) return false;
  const start = index > 0 && /[\uDC00-\uDFFF]/.test(text[index]) ? index - 1 : index;
  return /[\p{L}\p{N}\p{M}_]/u.test(String.fromCodePoint(text.codePointAt(start)!));
}

/** Locate all overlapping occurrences just once for each distinct author-bound quote. */
function quoteStarts(text: string, quote: string) {
  const hits: number[] = [];
  if (quote)
    for (let at = text.indexOf(quote); at !== -1; at = text.indexOf(quote, at + 1)) hits.push(at);
  return hits;
}

/** Exact positions belong only to the snapshot that verified them. A deleted name must
 * never inherit a different occurrence's identity through the sole remaining quote. */
function locate(text: string, link: InlineEntityLink, hits: number[], wasRepeated: boolean) {
  const saved = savedSources.get(link);
  if (
    saved === text &&
    (link.status === 'verified' || link.status === 'missing') &&
    text.startsWith(link.text, link.range_start) &&
    link.range_end === link.range_start + link.text.length
  )
    return link.range_start;
  if (link.status === 'ambiguous') return undefined;
  if (hits.length === 1 && !wasRepeated) return hits[0];
  if (!link.anchor) return undefined;
  const { before, after } = link.anchor;
  let candidate: number | undefined;
  for (const start of hits) {
    if (
      text.slice(Math.max(0, start - before.length), start) !== before ||
      !text.startsWith(after, start + link.text.length)
    )
      continue;
    if (candidate !== undefined) return undefined;
    candidate = start;
  }
  if (candidate !== undefined && saved && wasRepeated && saved !== text) {
    const context = before + link.text + after;
    if (saved.indexOf(context) !== saved.lastIndexOf(context)) return undefined;
  }
  return candidate;
}

/** One row per occurrence, even if several old bindings need repair. When a verified
 * owner and an ambiguous quote coexist, reserve the latter's other possible locations. */
function boundMentions(
  text: string,
  entries: WorkspaceWorldEntry[],
  links: InlineEntityLink[],
  spans: EntityMention[],
) {
  const owners = new Set(entries.map((e) => e.id));
  const groups = new Map<string, InlineEntityLink[]>();
  for (const link of links) {
    if (!link.text) continue;
    const group = groups.get(link.text) ?? [];
    group.push(link);
    groups.set(link.text, group);
  }
  const rows: EntityMention[] = [];
  for (const [quote, group] of groups) {
    const hits = quoteStarts(text, quote);
    const saved = savedSources.get(group[0]);
    const repeated =
      group.length > 1 ||
      (!!saved && saved !== text && saved.indexOf(quote) !== saved.lastIndexOf(quote));
    const assigned = new Map<number, InlineEntityLink | null>();
    let unresolved: InlineEntityLink | undefined;
    for (const link of group) {
      const start = locate(text, link, hits, repeated);
      if (start === undefined) {
        unresolved ??= link;
        continue;
      }
      assigned.set(start, assigned.has(start) ? null : link);
    }
    for (const start of hits) {
      if (!assigned.has(start) && !unresolved) continue;
      const match = assigned.get(start);
      const verified = !!match && match.status === 'verified' && owners.has(match.entry_id);
      const end = start + quote.length;
      const candidate = match ?? unresolved;
      rows.push({
        start,
        end,
        text: quote,
        label: quote,
        // A rename can remove the last automatic alias. Keep the original owner
        // available for an explicit repair, never as an inferred clickable target.
        candidates:
          !verified && candidate && owners.has(candidate.entry_id) ? [candidate.entry_id] : [],
        entryId: verified ? match.entry_id : undefined,
        explicit: verified,
        unresolved: !verified,
        replaceLinkId: candidate?.status === 'verified' ? undefined : candidate?.id,
      });
    }
  }
  rows.sort((a, b) => a.start - b.start || b.end - a.end);
  // Names of different lengths can overlap after a move. Neither may claim the passage.
  let longest: EntityMention | undefined;
  for (const row of rows) {
    if (longest && longest.end > row.start) {
      for (const item of [row, longest]) {
        item.entryId = undefined;
        item.explicit = false;
        item.unresolved = true;
      }
    }
    if (!longest || row.end > longest.end) longest = row;
  }
  const starts = new Map<number, EntityMention[]>();
  for (const row of rows) {
    const range = starts.get(row.start) ?? [];
    range.push(row);
    starts.set(row.start, range);
  }
  for (const span of spans) {
    const row = starts.get(span.start)?.find((r) => r.end === span.end);
    if (row) row.candidates = span.candidates;
  }
  return rows;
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
  // Restrict incremental work to related large sources. A selection, a new catalog or
  // a different document always gets exact matching even when two texts share a prefix.
  const previous = recent.find((row) => row.text.length >= 8192);
  const spans =
    previous && text.length >= 8192
      ? previous.text === text
        ? previous.spans
        : updateCandidates(previous, text, entries)
      : candidatesIn(text, entries);
  const result = chooseMentions(text, entries, links, spans);
  recent.unshift({ text, links: links.slice(), result, spans });
  recent.length = Math.min(recent.length, 2);
  projections.set(entries, recent);
  return result;
}

/** Find a maximal common prefix/suffix using native string comparisons in bounded blocks.
 * No assumptions about where an author edited, pasted, undid or replaced prose are needed. */
function commonUnits(before: string, after: string, backwards: boolean, skip = 0) {
  const limit = Math.min(before.length, after.length) - skip;
  let n = 0;
  const step = 8192;
  while (n + step <= limit) {
    const a = backwards ? before.length - n - step : n;
    const b = backwards ? after.length - n - step : n;
    if (!after.startsWith(before.slice(a, a + step), b)) break;
    n += step;
  }
  while (
    n < limit &&
    before.charCodeAt(backwards ? before.length - n - 1 : n) ===
      after.charCodeAt(backwards ? after.length - n - 1 : n)
  )
    n++;
  return n;
}

/** Index unfiltered candidates so a change to one long label or author choice can
 * reveal previously hidden shorter matches without scanning every label again. */
function candidatesIn(text: string, entries: WorkspaceWorldEntry[], from = 0, to = text.length) {
  const width = catalog(entries).width;
  // Include complete neighboring scalars for word boundaries, including surrogate pairs.
  const base = Math.max(0, from - 2);
  const section = text.slice(base, to + width + 2);
  const { folded, original } = foldOriginal(section);
  const spans = new Map<string, { start: number; end: number; owners: Map<string, string> }>();
  for (const { owner, label, needle } of catalog(entries).labels) {
    for (
      let index = folded.indexOf(needle);
      index >= 0;
      index = folded.indexOf(needle, index + 1)
    ) {
      const start = base + original(index);
      if (start < from || start >= to) continue;
      const end = base + original(index + needle.length - 1) + 1;
      if (wordAt(text, start - 1) || wordAt(text, end)) continue;
      const key = start + ':' + end;
      const span = spans.get(key) ?? { start, end, owners: new Map<string, string>() };
      if (!span.owners.has(owner)) span.owners.set(owner, label);
      spans.set(key, span);
    }
  }
  const result: EntityMention[] = [];
  for (const { start, end, owners } of spans.values()) {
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
  return result.sort((a, b) => a.start - b.start || b.end - a.end);
}

/** A changed character can affect a label starting at most one folded label width plus
 * a boundary scalar earlier. This holds for multiline names and very long paragraphs. */
function updateCandidates(
  previous: { text: string; spans: EntityMention[] },
  text: string,
  entries: WorkspaceWorldEntry[],
) {
  const head = commonUnits(previous.text, text, false);
  const tail = commonUnits(previous.text, text, true, head);
  const from = Math.max(0, head - catalog(entries).width - 2);
  const to = Math.min(text.length, text.length - tail + 2);
  const delta = text.length - previous.text.length;
  const result: EntityMention[] = [];
  let i = 0;
  while (i < previous.spans.length && previous.spans[i].start < from)
    result.push(previous.spans[i++]);
  for (const hit of candidatesIn(text, entries, from, to)) result.push(hit);
  for (; i < previous.spans.length; i++) {
    const hit = previous.spans[i];
    if (hit.start >= to - delta)
      result.push(delta ? { ...hit, start: hit.start + delta, end: hit.end + delta } : hit);
  }
  return result;
}

/** Author choices reserve their ranges before longest aliases. Keep the common case
 * with disjoint aliases allocation-free once the ordered candidate list is available. */
function chooseMentions(
  text: string,
  entries: WorkspaceWorldEntry[],
  links: InlineEntityLink[],
  spans: EntityMention[],
) {
  if (!links.length && !spans.some((span, i) => i > 0 && spans[i - 1].end > span.start))
    return spans;
  const result = links.length ? boundMentions(text, entries, links, spans) : [];
  const occupied = new Uint8Array(text.length);
  for (const row of result) occupied.fill(1, row.start, row.end);
  const ordered = spans
    .slice()
    .sort((a, b) => b.end - b.start - (a.end - a.start) || a.start - b.start);
  for (const hit of ordered) {
    if (occupied.subarray(hit.start, hit.end).includes(1)) continue;
    occupied.fill(1, hit.start, hit.end);
    result.push(hit);
  }
  return result.sort((a, b) => a.start - b.start);
}

/** Full projection for independent viewport slices and equivalence checks. */
export function scanMentions(
  text: string,
  entries: WorkspaceWorldEntry[],
  links: InlineEntityLink[],
) {
  return chooseMentions(text, entries, links, candidatesIn(text, entries));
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
