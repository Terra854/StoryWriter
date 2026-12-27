/** Share a single serialization across extensions, change handlers and prop reconciliation. */
import type { Text } from '@codemirror/state';

const serialized = new WeakMap<Text, string>();

/** CodeMirror Text is immutable. Replacing the document creates a fresh cache key. */
export function editorText(doc: Text): string {
  let value = serialized.get(doc);
  if (value === undefined) {
    value = doc.toString();
    serialized.set(doc, value);
  }
  return value;
}
