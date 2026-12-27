/** Project raw Markdown into landmarks and movable prose without normalizing the author's file. */

/** Offsets are UTF-16 positions in the original buffer, including both halves of a CRLF. */
export interface SceneRange {
  start: number;
  end: number;
}

/** Only structural lines outside fenced examples and a leading YAML header become landmarks. */
export function sceneRanges(
  source: string,
  landmark?: (text: string, line: number, start: number, separator: boolean) => void,
): SceneRange[] {
  const ranges: SceneRange[] = [];
  const header =
    /^---[ \t]*(?:\r\n?|\n)(?=[^\r\n]+:)[\s\S]*?(?:\r\n?|\n)---[ \t]*(?:\r\n?|\n|$)/.exec(
      source,
    )?.[0].length ?? 0;
  let fence = '',
    line = 0,
    start = -1,
    end = 0;
  for (const match of source.matchAll(/[^\r\n]*(?:\r\n?|\n|$)/g)) {
    line++;
    const at = match.index!;
    if (at < header || !match[0]) continue;
    const raw = match[0].replace(/[\r\n]+$/, '');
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

/** CodeMirror represents every newline as one unit, including in mixed-ending manuscripts. */
export function editorOffset(raw: string, at: number) {
  return raw.slice(0, Math.max(0, at)).replace(/\r\n?/g, '\n').length;
}

/** Translate a CodeMirror cursor back to the persisted UTF-16 range before splitting prose. */
export function sourceOffset(raw: string, at: number) {
  if (!raw.includes('\r\n')) return Math.min(Math.max(at, 0), raw.length);
  let pos = 0;
  for (let i = 0; i < at && pos < raw.length; i++)
    pos += raw[pos] === '\r' && raw[pos + 1] === '\n' ? 2 : 1;
  return pos;
}
