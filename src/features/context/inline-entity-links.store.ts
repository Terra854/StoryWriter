/**
 * Owns client-side state transitions for Inline entity links. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import type { InlineEntityLink } from './inline-entity-links.types';

/**
 * Performs the build Inline Entity Links operation used by the Inline entity links workflow.
 */
export function buildInlineEntityLinks(
  content: string,
  entries: WorkspaceWorldEntry[],
  documentId: string,
): InlineEntityLink[] {
  const links: InlineEntityLink[] = [];
  const occupied: Array<{ start: number; end: number }> = [];
  const candidates = entries
    .flatMap((entry) =>
      [entry.name, ...(entry.aliases ?? [])].filter(Boolean).map((label) => ({ entry, label })),
    )
    .sort((left, right) => right.label.length - left.label.length);

  for (const { entry, label } of candidates) {
    for (const range of findEntityRanges(content, label)) {
      if (occupied.some((used) => rangesOverlap(used.start, used.end, range.start, range.end))) {
        continue;
      }
      occupied.push(range);
      links.push({
        id: `link_${documentId}_${range.start}_${entry.id}`,
        document_id: documentId,
        entry_id: entry.id,
        range_start: range.start,
        range_end: range.end,
        text: content.slice(range.start, range.end),
      });
    }
  }

  return links.sort((left, right) => left.range_start - right.range_start);
}

/**
 * Performs the find Entity Ranges operation used by the Inline entity links workflow.
 */
function findEntityRanges(content: string, label: string): Array<{ start: number; end: number }> {
  const ranges: Array<{ start: number; end: number }> = [];
  const needle = label.trim().toLocaleLowerCase();
  if (!needle) return ranges;

  const haystack = content.toLocaleLowerCase();
  let index = haystack.indexOf(needle);
  while (index >= 0) {
    const end = index + needle.length;
    if (isBoundary(content[index - 1]) && isBoundary(content[end])) {
      ranges.push({ start: index, end });
    }
    index = haystack.indexOf(needle, index + 1);
  }
  return ranges;
}

/**
 * Performs the ranges Overlap operation used by the Inline entity links workflow.
 */
function rangesOverlap(leftStart: number, leftEnd: number, rightStart: number, rightEnd: number) {
  return leftStart < rightEnd && rightStart < leftEnd;
}

/**
 * Performs the is Boundary operation used by the Inline entity links workflow.
 */
function isBoundary(value: string | undefined) {
  return value == null || !/[\p{L}\p{N}_]/u.test(value);
}
