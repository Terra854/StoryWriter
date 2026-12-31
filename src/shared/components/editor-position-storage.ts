/** App-local viewport hints. Only a version-bound opaque key and numeric coordinates leave memory. */
import type { Text } from '@codemirror/state';

const STORE = 'storywriter.editor.positions.v1';
const MAX_ROWS = 128;

/** Positions use CodeMirror's normalized UTF-16 units, including the original selection direction. */
export interface Viewport {
  anchor: number;
  head: number;
  length: number;
  top: number;
}

type Row = Viewport & { key: string };

/** Hash only owner metadata. Never send the chapter, its title, or the selected text to storage. */
export async function positionKey(identity: string): Promise<string | null> {
  try {
    const bytes = new globalThis.TextEncoder().encode(identity);
    const digest = await globalThis.crypto.subtle.digest('SHA-256', bytes);
    return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, '0')).join(
      '',
    );
  } catch {
    // When secure storage primitives are unavailable, live tabs still have their own history.
    return null;
  }
}

/** Treat old, malformed and full stores as optional preferences. Bound parsing before decoding. */
function rows(): Row[] {
  try {
    const raw = localStorage.getItem(STORE);
    if (!raw || raw.length > 64 * 1024) return [];
    const list: unknown = JSON.parse(raw);
    if (!Array.isArray(list)) return [];
    return list.slice(0, MAX_ROWS).flatMap((row) => {
      if (!row || typeof row.key !== 'string' || !/^[a-f0-9]{64}$/.test(row.key)) return [];
      const { key, anchor, head, length, top } = row;
      if (
        ![anchor, head, length].every((n) => Number.isSafeInteger(n) && n >= 0 && n <= length) ||
        !Number.isFinite(top) ||
        top < 0 ||
        top > 1_000_000_000
      )
        return [];
      return [{ key, anchor, head, length, top }];
    });
  } catch {
    return [];
  }
}

/** Invalid offsets are discarded, never clamped into unrelated text or the middle of an emoji. */
export function savedViewport(key: string, doc: Text): Viewport | null {
  const row = rows().find((item) => item.key === key);
  if (!row || row.length !== doc.length) return null;
  for (const offset of [row.anchor, row.head]) {
    if (
      offset > 0 &&
      offset < doc.length &&
      /^[\uDC00-\uDFFF]$/.test(doc.sliceString(offset, offset + 1))
    )
      return null;
  }
  return row;
}

/** One bounded list is shared across projects. Storage denial cannot interfere with editing. */
export function saveViewport(key: string, point: Viewport) {
  try {
    const retained = rows()
      .filter((item) => item.key !== key)
      .slice(0, MAX_ROWS - 1);
    localStorage.setItem(STORE, JSON.stringify([{ key, ...point }, ...retained]));
  } catch {
    // A viewport is expendable. It must never change save status or prompt for draft recovery.
  }
}
