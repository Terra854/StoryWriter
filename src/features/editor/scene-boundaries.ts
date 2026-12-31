/** Project raw Markdown into landmarks and movable prose without normalizing the author's file. */

/** Offsets are UTF-16 positions in the original buffer, including both halves of a CRLF. */
export interface SceneRange {
  start: number;
  end: number;
}

/** Match the native opening_header grammar without rewriting CRLF or any editor offsets. */
function openingHeaderEnd(source: string) {
  let offset = /^[\uFEFF \t\r\n]*/.exec(source)![0].length;
  while (source.startsWith('<!--', offset)) {
    const end = source.indexOf('-->', offset + 4);
    if (end < 0) return 0;
    offset = end + 3;
    while (offset < source.length && /[ \t\r\n]/.test(source[offset])) offset++;
  }
  const lines = source.slice(offset).matchAll(/[^\r\n]*(?:\r\n?|\n|$)/g);
  if (lines.next().value?.[0].trimEnd() !== '---') return 0;
  let mapping = false;
  for (const line of lines) {
    const text = line[0].trim();
    if (!text || text.startsWith('#')) continue;
    if (!mapping) {
      const colon = text.indexOf(':');
      const key = colon < 0 ? '' : text.slice(0, colon).trim();
      if (!/^[\p{L}\p{N}_.-]+$/u.test(key) || !/\p{L}/u.test(key)) return 0;
      mapping = true;
    } else if (text === '---' || text === '...') {
      return offset + line.index! + line[0].length;
    }
  }
  return 0;
}

/** Only structural lines outside fenced examples and a leading YAML header become landmarks. */
export function sceneRanges(
  source: string,
  landmark?: (text: string, line: number, start: number, separator: boolean) => void,
): SceneRange[] {
  const ranges: SceneRange[] = [];
  const header = openingHeaderEnd(source);
  let fence = '',
    line = 0,
    start = -1,
    end = 0;
  // This scan runs on each edit. Track both delimiters monotonically so a large LF-only
  // document never rescans its entire suffix for a missing CR (and vice versa). Skip
  // empty lines without allocating regex matches or trimming newline characters.
  let cr = source.indexOf('\r');
  let lf = source.indexOf('\n');
  for (let next = 0; next < source.length; ) {
    line++;
    const at = next;
    const until = Math.min(cr < 0 ? source.length : cr, lf < 0 ? source.length : lf);
    next = until + (until === cr && lf === cr + 1 ? 2 : 1);
    if (cr === until) cr = source.indexOf('\r', next);
    if (lf >= 0 && lf < next) lf = source.indexOf('\n', next);
    if (at < header || at === until) continue;
    const raw = source.slice(at, until);
    const text = raw.trim();
    if (!text) continue;
    const marker = /^(\x60{3,}|~{3,})/.exec(text)?.[0];
    const hidden = !!fence || !!marker;
    if (fence) {
      if (marker?.startsWith(fence) && marker === text) fence = '';
    } else if (marker) fence = marker;
    const separator = !hidden && /^(?:-{3,}|\*{3,}|#{3,})$/.test(text);
    if (!hidden) landmark?.(raw, line, at, separator);
    if (separator) {
      if (start >= 0) ranges.push({ start, end });
      start = -1;
    } else {
      if (start < 0) start = at;
      end = at + raw.length;
    }
  }
  if (start >= 0) ranges.push({ start, end });
  return ranges;
}

/** Cache positions of the extra CR units for one immutable source only. A cursor move,
 * selection and scene breadcrumb can share the same mapping, even near the last line. */
let indexed: { raw: string; breaks: number[] } | undefined;

/** Count complete CRLF pairs before a boundary in either coordinate system. */
function priorPairs(raw: string, boundary: number, editor: boolean) {
  if (indexed?.raw !== raw) {
    const breaks: number[] = [];
    for (let at = raw.indexOf('\r\n'); at !== -1; at = raw.indexOf('\r\n', at + 2)) breaks.push(at);
    indexed = { raw, breaks };
  }
  const { breaks } = indexed;
  let lo = 0,
    hi = breaks.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    // The first editor position after this newline loses one unit per preceding pair.
    const after = editor ? breaks[mid] + 1 - mid : breaks[mid] + 2;
    if (after <= boundary) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

/** CodeMirror represents every newline as one unit, including in mixed-ending manuscripts. */
export function editorOffset(raw: string, at: number) {
  const index = Math.min(Math.max(at, 0), raw.length);
  return index - priorPairs(raw, index, false);
}

/** Translate a CodeMirror cursor back to the persisted UTF-16 range before splitting prose. */
export function sourceOffset(raw: string, at: number) {
  const index = Math.max(at, 0);
  return Math.min(raw.length, index + priorPairs(raw, index, true));
}
