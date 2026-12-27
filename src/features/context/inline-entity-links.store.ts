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

/** Fold each scalar separately and map every emitted unit back to its original
 * UTF-16 span. This also handles a lowercase expansion before the actual match. */
function foldOriginal(text: string) {
  const starts: number[] = [];
  const ends: number[] = [];
  let offset = 0;
  let folded = '';
  for (const scalar of text) {
    const lower = scalar.toLowerCase();
    for (let i = 0; i < lower.length; i++) {
      starts.push(offset);
      ends.push(offset + scalar.length);
    }
    offset += scalar.length;
    folded += lower;
  }
  return { folded, starts, ends };
}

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
  // ASCII lowercasing preserves every UTF-16 position. Avoid two per-character
  // offset arrays on the hot path while retaining scalar mapping for expansions.
  const mapping = /[^\p{ASCII}]/u.test(text) ? foldOriginal(text) : null;
  const folded = mapping?.folded ?? text.toLowerCase();
  const spans = new Map<string, { start: number; end: number; owners: Map<string, string> }>();
  const allowed = new Set(entries.map((entry) => entry.id));
  for (const entry of entries) {
    for (const raw of [entry.name, ...(entry.aliases ?? [])]) {
      const label = raw.trim();
      if (!label) continue;
      const needle = Array.from(label, (scalar) => scalar.toLowerCase()).join('');
      let index = folded.indexOf(needle);
      while (index >= 0) {
        const start = mapping ? mapping.starts[index] : index;
        const end = mapping ? mapping.ends[index + needle.length - 1] : index + needle.length;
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
  return result.sort((a, b) => a.start - b.start);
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
