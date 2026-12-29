/** Keep original Markdown separators alongside CodeMirror's normalized document and undo stack. */
import { invertedEffects } from '@codemirror/commands';
import { StateEffect, StateField, type EditorState, type Transaction } from '@codemirror/state';
import { sourceOffset } from '../../features/editor/scene-boundaries';
import { editorText } from './editor-text';

/** Parent replacements carry the complete raw value, even when only separators changed. */
export const replaceSource = StateEffect.define<string>();
/** An undo event retains separators only, never a second copy of the chapter's prose. */
const restoreBreaks = StateEffect.define<string>();

/** Read raw editor offsets when available. Standalone extensions may use plain CodeMirror. */
export function manuscriptSource(state: EditorState): string {
  return state.field(source, false) ?? editorText(state.doc);
}

/** Apply edits in their original coordinate space. Preserve untouched runs byte for byte. */
function project(raw: string, change: Transaction): string {
  let breaks: string | undefined;
  for (const effect of change.effects) {
    if (effect.is(replaceSource)) return effect.value;
    // CodeMirror groups inverse effects newest first. The oldest represents the start
    // of this undo group, including text which may now have no visible line break.
    if (effect.is(restoreBreaks)) breaks = effect.value;
  }
  if (breaks !== undefined && breaks.length === change.newDoc.lines - 1) {
    let i = 0;
    return editorText(change.newDoc).replace(/\n/g, () => {
      const kind = breaks![i++];
      return kind === 'C' ? '\r\n' : kind === 'R' ? '\r' : '\n';
    });
  }
  if (!change.docChanged) return raw;
  if (!raw.includes('\r')) return editorText(change.newDoc);
  const separator = raw.match(/\r\n?|\n/)?.[0] ?? '\n';
  let at = 0;
  let result = '';
  change.changes.iterChanges((from, to, _start, _end, inserted) => {
    const start = sourceOffset(raw, from);
    const end = sourceOffset(raw, to);
    const unchanged =
      to > from &&
      inserted.length === to - from &&
      raw.slice(start, end).replace(/\r\n?/g, '\n') === inserted.toString();
    result +=
      raw.slice(at, start) +
      (unchanged ? raw.slice(start, end) : inserted.sliceString(0, inserted.length, separator));
    at = end;
  });
  return result + raw.slice(at);
}

const source = StateField.define<string>({
  create: (state) => editorText(state.doc),
  update: project,
});

/** Ordinary typing creates no separator history. Deletions, multiline replacements and
 * undo/redo that may change a separator need the prior sequence to invert losslessly. */
const invertBreaks = invertedEffects.of((change) => {
  let needed = change.effects.some(
    (effect) => effect.is(replaceSource) || effect.is(restoreBreaks),
  );
  if (!needed && !change.docChanged) return [];
  const raw = manuscriptSource(change.startState);
  if (!needed && !raw.includes('\r')) return [];
  if (!needed)
    change.changes.iterChanges((from, to, _start, _end, inserted) => {
      needed ||=
        inserted.lines > 1 ||
        change.startState.doc.lineAt(from).number !== change.startState.doc.lineAt(to).number;
    });
  if (!needed) return [];
  const endings = raw.replace(/[^\r\n]+|\r\n|\r|\n/g, (run) =>
    run === '\r\n' ? 'C' : run === '\r' ? 'R' : run === '\n' ? 'L' : '',
  );
  return [restoreBreaks.of(endings)];
});

/** Initialize the raw source before any extension reads a link, selection or history entry. */
export function manuscriptSourceExtensions(raw: string) {
  return [source.init(() => raw), invertBreaks];
}
