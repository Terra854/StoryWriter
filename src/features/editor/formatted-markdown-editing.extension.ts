/**
 * Builds the editor extension for Formatted markdown editing. Isolating CodeMirror behavior
 * here keeps document editing rules reusable across views.
 */
import { editorText } from '../../shared/components/editor-text';
import {
  EditorState,
  Transaction,
  type ChangeSpec,
  type Extension,
  type Range,
  type Text,
} from '@codemirror/state';
import {
  Decoration,
  ViewPlugin,
  WidgetType,
  type DecorationSet,
  type EditorView,
  type ViewUpdate,
} from '@codemirror/view';

/**
 * Encapsulates Hidden Markdown Marker Widget behavior for the Formatted markdown editing
 * workflow.
 */
class HiddenMarkdownMarkerWidget extends WidgetType {
  toDOM() {
    const span = document.createElement('span');
    span.className = 'cm-md-hidden-marker';
    span.setAttribute('aria-hidden', 'true');
    return span;
  }
}

/**
 * Encapsulates Bullet Marker Widget behavior for the Formatted markdown editing workflow.
 */
class BulletMarkerWidget extends WidgetType {
  constructor(private readonly label = '•') {
    super();
  }

  toDOM() {
    const span = document.createElement('span');
    span.className = 'cm-md-list-marker';
    span.setAttribute('aria-hidden', 'true');
    span.textContent = this.label;
    return span;
  }
}

/**
 * Encapsulates Quote Marker Widget behavior for the Formatted markdown editing workflow.
 */
class QuoteMarkerWidget extends WidgetType {
  toDOM() {
    const span = document.createElement('span');
    span.className = 'cm-md-quote-marker';
    span.setAttribute('aria-hidden', 'true');
    span.textContent = ' ';
    return span;
  }
}

/**
 * Encapsulates Scene Break Widget behavior for the Formatted markdown editing workflow.
 */
class SceneBreakWidget extends WidgetType {
  toDOM() {
    const span = document.createElement('span');
    span.className = 'cm-md-scene-break';
    span.setAttribute('aria-label', 'Scene break');
    return span;
  }
}

/**
 * Performs the formatted Markdown Extension operation used by the Formatted markdown editing
 * workflow.
 */
export function formattedMarkdownExtension(): Extension {
  return [
    formattedMarkdownPlugin,
    EditorState.transactionFilter.of((transaction) => {
      if (!transaction.docChanged || !transaction.isUserEvent('delete')) return transaction;
      const cleanupChanges = markdownDeletionCleanupChanges(transaction);
      if (cleanupChanges.length === 0) return transaction;
      return [transaction, { changes: cleanupChanges, sequential: true }];
    }),
  ];
}

/**
 * Encapsulates Formatted Markdown Plugin behavior for the Formatted markdown editing workflow.
 */
class FormattedMarkdownPlugin {
  decorations: DecorationSet;

  constructor(view: EditorView) {
    this.decorations = buildFormattedMarkdownDecorations(view);
  }

  update(update: ViewUpdate) {
    if (update.docChanged || update.viewportChanged) {
      this.decorations = buildFormattedMarkdownDecorations(update.view);
    }
  }
}

/**
 * Stores the formatted Markdown Plugin value used by the Formatted markdown editing workflow.
 */
const formattedMarkdownPlugin = ViewPlugin.fromClass(FormattedMarkdownPlugin, {
  decorations: (plugin) => plugin.decorations,
});

/**
 * Performs the build Formatted Markdown Decorations operation used by the Formatted markdown
 * editing workflow.
 */
function buildFormattedMarkdownDecorations(view: EditorView): DecorationSet {
  const ranges: Range<Decoration>[] = [];
  const boundaries = codeFences(view.state.doc);
  for (const { from, to } of view.visibleRanges) {
    let position = from;
    let next = firstFenceAtOrAfter(boundaries, view.state.doc.lineAt(from).from);
    while (position <= to) {
      const line = view.state.doc.lineAt(position);
      if (line.from === boundaries[next]) {
        addReplacement(
          Decoration.replace({ widget: new HiddenMarkdownMarkerWidget() }),
          line.from,
          line.to,
          ranges,
        );
        ranges.push(Decoration.line({ class: 'cm-md-code-fence-line' }).range(line.from));
        next++;
      } else if (next % 2) {
        ranges.push(Decoration.line({ class: 'cm-md-code-block-line' }).range(line.from));
        if (line.from < line.to) {
          ranges.push(
            Decoration.mark({ class: 'cm-md-code-block-text' }).range(line.from, line.to),
          );
        }
      } else {
        addLineDecorations(line.from, line.to, line.text, ranges);
      }
      if (line.to >= to || line.number >= view.state.doc.lines) break;
      position = line.to + 1;
    }
  }

  ranges.sort((left, right) => left.from - right.from || left.to - right.to);
  return Decoration.set(ranges, true);
}

/**
 * Performs the add Line Decorations operation used by the Formatted markdown editing workflow.
 */
function addLineDecorations(
  lineFrom: number,
  lineTo: number,
  text: string,
  ranges: Range<Decoration>[],
) {
  const trimmed = text.trim();
  if (isSceneBreak(trimmed)) {
    addReplacement(
      Decoration.replace({ widget: new SceneBreakWidget(), block: false }),
      lineFrom,
      lineTo,
      ranges,
    );
    ranges.push(Decoration.line({ class: 'cm-md-scene-break-line' }).range(lineFrom));
    return;
  }

  const leadingWhitespace = text.length - text.trimStart().length;
  const contentStart = lineFrom + leadingWhitespace;
  const body = text.slice(leadingWhitespace);

  addHeadingDecorations(contentStart, body, ranges);
  addBlockDecorations(contentStart, body, ranges);
  addInlineDecorations(lineFrom, lineTo, text, ranges);
}

/**
 * Performs the add Heading Decorations operation used by the Formatted markdown editing
 * workflow.
 */
function addHeadingDecorations(lineFrom: number, text: string, ranges: Range<Decoration>[]) {
  const match = text.match(/^(#{1,6})(\s+)(\S.*)$/);
  if (!match) return;
  const markerEnd = lineFrom + match[1].length + match[2].length;
  const level = match[1].length;
  addReplacement(
    Decoration.replace({ widget: new HiddenMarkdownMarkerWidget() }),
    lineFrom,
    markerEnd,
    ranges,
  );
  ranges.push(
    Decoration.line({ class: `cm-md-heading-line cm-md-heading-${level}` }).range(lineFrom),
  );
  ranges.push(
    Decoration.mark({ class: `cm-md-heading-text cm-md-heading-text-${level}` }).range(
      markerEnd,
      lineFrom + text.length,
    ),
  );
}

/**
 * Performs the add Block Decorations operation used by the Formatted markdown editing
 * workflow.
 */
function addBlockDecorations(lineFrom: number, text: string, ranges: Range<Decoration>[]) {
  const quote = text.match(/^>\s?/);
  if (quote) {
    addReplacement(
      Decoration.replace({ widget: new QuoteMarkerWidget() }),
      lineFrom,
      lineFrom + quote[0].length,
      ranges,
    );
    ranges.push(Decoration.line({ class: 'cm-md-quote-line' }).range(lineFrom));
    return;
  }

  const unordered = text.match(/^[-*+]\s+/);
  if (unordered) {
    addReplacement(
      Decoration.replace({ widget: new BulletMarkerWidget() }),
      lineFrom,
      lineFrom + unordered[0].length,
      ranges,
    );
    ranges.push(Decoration.line({ class: 'cm-md-list-line' }).range(lineFrom));
    return;
  }

  const ordered = text.match(/^(\d+)[.)]\s+/);
  if (ordered) {
    addReplacement(
      Decoration.replace({ widget: new BulletMarkerWidget(`${ordered[1]}.`) }),
      lineFrom,
      lineFrom + ordered[0].length,
      ranges,
    );
    ranges.push(Decoration.line({ class: 'cm-md-list-line' }).range(lineFrom));
  }
}

/**
 * Performs the add Inline Decorations operation used by the Formatted markdown editing
 * workflow.
 */
function addInlineDecorations(
  lineFrom: number,
  lineTo: number,
  text: string,
  ranges: Range<Decoration>[],
) {
  for (const match of findDelimited(text, '**')) {
    addWrappedTextDecorations(
      lineFrom + match.openStart,
      lineFrom + match.contentStart,
      lineFrom + match.contentEnd,
      lineFrom + match.closeEnd,
      'cm-md-bold',
      ranges,
    );
  }
  for (const match of findDelimited(text, '*')) {
    if (text[match.openStart - 1] === '*' || text[match.closeEnd] === '*') continue;
    addWrappedTextDecorations(
      lineFrom + match.openStart,
      lineFrom + match.contentStart,
      lineFrom + match.contentEnd,
      lineFrom + match.closeEnd,
      'cm-md-italic',
      ranges,
    );
  }
  for (const match of findDelimited(text, '__')) {
    addWrappedTextDecorations(
      lineFrom + match.openStart,
      lineFrom + match.contentStart,
      lineFrom + match.contentEnd,
      lineFrom + match.closeEnd,
      'cm-md-bold',
      ranges,
    );
  }
  for (const match of findDelimited(text, '_')) {
    if (text[match.openStart - 1] === '_' || text[match.closeEnd] === '_') continue;
    addWrappedTextDecorations(
      lineFrom + match.openStart,
      lineFrom + match.contentStart,
      lineFrom + match.contentEnd,
      lineFrom + match.closeEnd,
      'cm-md-italic',
      ranges,
    );
  }
  for (const match of findDelimited(text, '~~')) {
    addWrappedTextDecorations(
      lineFrom + match.openStart,
      lineFrom + match.contentStart,
      lineFrom + match.contentEnd,
      lineFrom + match.closeEnd,
      'cm-md-strike',
      ranges,
    );
  }
  for (const match of findDelimited(text, '`')) {
    if (text[match.openStart - 1] === '`' || text[match.closeEnd] === '`') continue;
    addWrappedTextDecorations(
      lineFrom + match.openStart,
      lineFrom + match.contentStart,
      lineFrom + match.contentEnd,
      lineFrom + match.closeEnd,
      'cm-md-inline-code',
      ranges,
    );
  }

  const linkPattern = /\[([^\]\n]+)\]\(([^)\n]+)\)/g;
  for (const match of text.matchAll(linkPattern)) {
    const start = match.index ?? 0;
    const labelStart = start + 1;
    const labelEnd = labelStart + match[1].length;
    const closeStart = labelEnd;
    const closeEnd = start + match[0].length;
    if (lineFrom + closeEnd > lineTo) continue;
    addReplacement(
      Decoration.replace({ widget: new HiddenMarkdownMarkerWidget() }),
      lineFrom + start,
      lineFrom + labelStart,
      ranges,
    );
    ranges.push(
      Decoration.mark({ class: 'cm-md-link' }).range(lineFrom + labelStart, lineFrom + labelEnd),
    );
    addReplacement(
      Decoration.replace({ widget: new HiddenMarkdownMarkerWidget() }),
      lineFrom + closeStart,
      lineFrom + closeEnd,
      ranges,
    );
  }
}

/**
 * Performs the add Wrapped Text Decorations operation used by the Formatted markdown editing
 * workflow.
 */
function addWrappedTextDecorations(
  openStart: number,
  contentStart: number,
  contentEnd: number,
  closeEnd: number,
  className: string,
  ranges: Range<Decoration>[],
) {
  if (contentStart >= contentEnd) return;
  addReplacement(
    Decoration.replace({ widget: new HiddenMarkdownMarkerWidget() }),
    openStart,
    contentStart,
    ranges,
  );
  ranges.push(Decoration.mark({ class: className }).range(contentStart, contentEnd));
  addReplacement(
    Decoration.replace({ widget: new HiddenMarkdownMarkerWidget() }),
    contentEnd,
    closeEnd,
    ranges,
  );
}

/**
 * Performs the add Replacement operation used by the Formatted markdown editing workflow.
 */
function addReplacement(
  decoration: Decoration,
  from: number,
  to: number,
  ranges: Range<Decoration>[],
) {
  if (from >= to) return;
  ranges.push(decoration.range(from, to));
}

/**
 * Performs the find Delimited operation used by the Formatted markdown editing workflow.
 */
function findDelimited(text: string, marker: string) {
  const matches: Array<{
    openStart: number;
    contentStart: number;
    contentEnd: number;
    closeEnd: number;
  }> = [];
  let cursor = 0;
  while (cursor < text.length) {
    const openStart = text.indexOf(marker, cursor);
    if (openStart < 0) break;
    const contentStart = openStart + marker.length;
    const closeStart = text.indexOf(marker, contentStart);
    if (closeStart < 0) break;
    if (closeStart > contentStart) {
      matches.push({
        openStart,
        contentStart,
        contentEnd: closeStart,
        closeEnd: closeStart + marker.length,
      });
    }
    cursor = closeStart + marker.length;
  }
  return matches;
}

/**
 * Performs the is Scene Break operation used by the Formatted markdown editing workflow.
 */
function isSceneBreak(line: string): boolean {
  return /^-{3,}$/.test(line) || /^\*{3,}$/.test(line) || /^#{3,}$/.test(line);
}

/** Immutable CodeMirror documents own their fence offsets. Scroll and selection changes
 * reuse the index rather than matching every preceding line at each viewport boundary. */
const fenceCache = new WeakMap<Text, number[]>();

/** Match the scene scanner's trimmed, same-marker closing rule. Shorter runs or markers
 * followed by prose inside a block remain literal code, even after scrolling past the opener. */
function codeFences(doc: Text) {
  const cached = fenceCache.get(doc);
  if (cached) return cached;
  const offsets: number[] = [];
  const text = editorText(doc);
  if (text.includes('```') || text.includes('~~~')) {
    let open = '';
    for (const match of text.matchAll(/^[^\S\n]*(\x60{3,}|~{3,})[^\n]*/gm)) {
      const at = match.index!;
      if (at && text[at - 1] !== '\n') continue;
      const marker = match[1];
      if (open && (!marker.startsWith(open) || marker !== match[0].trim())) continue;
      offsets.push(at);
      open = open ? '' : marker;
    }
  }
  fenceCache.set(doc, offsets);
  return offsets;
}

/** An odd number of earlier markers means the viewport starts inside a code block. */
function firstFenceAtOrAfter(offsets: number[], position: number) {
  let low = 0,
    high = offsets.length;
  while (low < high) {
    const mid = (low + high) >>> 1;
    if (offsets[mid] < position) low = mid + 1;
    else high = mid;
  }
  return low;
}

/**
 * Performs the markdown Deletion Cleanup Changes operation used by the Formatted markdown
 * editing workflow.
 */
function markdownDeletionCleanupChanges(transaction: Transaction): ChangeSpec[] {
  const changedLines = changedLineNumbers(transaction);
  const changes: ChangeSpec[] = [];

  for (const lineNumber of changedLines) {
    if (lineNumber < 1 || lineNumber > transaction.newDoc.lines) continue;
    const line = transaction.newDoc.line(lineNumber);
    const cleaned = cleanupMarkdownScaffoldLine(line.text);
    if (cleaned === line.text) continue;
    changes.push({ from: line.from, to: line.to, insert: cleaned });
  }

  return changes;
}

/**
 * Performs the changed Line Numbers operation used by the Formatted markdown editing workflow.
 */
function changedLineNumbers(transaction: Transaction): number[] {
  const lineNumbers = new Set<number>();
  transaction.changes.iterChangedRanges((_fromA, _toA, fromB, toB) => {
    const docLength = transaction.newDoc.length;
    const from = Math.max(0, Math.min(fromB, docLength));
    const to = Math.max(from, Math.min(toB, docLength));
    const startLine = transaction.newDoc.lineAt(from).number;
    const endLine = transaction.newDoc.lineAt(to).number;
    for (let lineNumber = startLine - 1; lineNumber <= endLine + 1; lineNumber += 1) {
      lineNumbers.add(lineNumber);
    }
  });
  return [...lineNumbers].sort((left, right) => left - right);
}

/**
 * Performs the cleanup Markdown Scaffold Line operation used by the Formatted markdown editing
 * workflow.
 */
function cleanupMarkdownScaffoldLine(text: string): string {
  const withoutEmptyInline = removeEmptyInlineScaffolding(text);
  if (text.trim().length > 0 && isMarkdownScaffoldingOnly(withoutEmptyInline)) {
    return '';
  }
  return withoutEmptyInline;
}

/**
 * Performs the remove Empty Inline Scaffolding operation used by the Formatted markdown
 * editing workflow.
 */
function removeEmptyInlineScaffolding(text: string): string {
  let previous = text;
  let next = text;
  do {
    previous = next;
    next = next
      .replace(/\*\*\s*\*\*/g, '')
      .replace(/__\s*__/g, '')
      .replace(/(^|[\s([{])\*\*(?=$|[\s)\]},.;:!?])/g, '$1')
      .replace(/(^|[\s([{])__(?=$|[\s)\]},.;:!?])/g, '$1')
      .replace(/(^|[^*])\*\s+\*(?!\*)/g, '$1')
      .replace(/(^|[^_])_\s+_(?!_)/g, '$1')
      .replace(/~~\s*~~/g, '')
      .replace(/`\s*`/g, '')
      .replace(/\[\s*\]\([^)\n]*\)/g, '');
  } while (next !== previous);
  return next;
}

/**
 * Performs the is Markdown Scaffolding Only operation used by the Formatted markdown editing
 * workflow.
 */
function isMarkdownScaffoldingOnly(text: string): boolean {
  let value = text.trim();
  if (!value) return true;
  value = value
    .replace(/^#{1,6}\s*/, '')
    .replace(/^>\s*/, '')
    .replace(/^[-*+]\s+\[[ xX]\]\s*/, '')
    .replace(/^[-*+]\s*/, '')
    .replace(/^\d+[.)]\s*/, '');
  value = removeEmptyInlineScaffolding(value).trim();
  if (!value) return true;
  return isSceneBreak(value) || /^[#*_`>\-[\]().\s]+$/.test(value);
}
