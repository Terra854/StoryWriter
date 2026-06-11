/**
 * Registers command-palette metadata for Formatted markdown editing. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
import { EditorSelection, Transaction } from '@codemirror/state';
import type { EditorView } from '@codemirror/view';

import type { MarkdownFormattingCommand } from './formatted-markdown-editing.types';

/**
 * Performs the run Markdown Formatting Command operation used by the Formatted markdown
 * editing workflow.
 */
export function runMarkdownFormattingCommand(
  view: EditorView | null,
  command: MarkdownFormattingCommand,
): boolean {
  if (!view) return false;
  switch (command) {
    case 'heading':
    case 'heading1':
      return applyHeading(view, 1);
    case 'heading2':
      return applyHeading(view, 2);
    case 'heading3':
      return applyHeading(view, 3);
    case 'heading4':
      return applyHeading(view, 4);
    case 'heading5':
      return applyHeading(view, 5);
    case 'heading6':
      return applyHeading(view, 6);
    case 'bold':
      return wrapSelection(view, '**', '**', 'bold text');
    case 'italic':
      return wrapSelection(view, '*', '*', 'italic text');
    case 'strikethrough':
      return wrapSelection(view, '~~', '~~', 'struck text');
    case 'inlineCode':
      return wrapSelection(view, '`', '`', 'code');
    case 'bulletList':
      return formatSelectedLines(view, () => '- ');
    case 'orderedList':
      return formatSelectedLines(view, (_line, index) => `${index + 1}. `);
    case 'taskList':
      return formatSelectedLines(view, () => '- [ ] ');
    case 'quote':
      return formatSelectedLines(view, () => '> ');
    case 'link':
      return applyLink(view);
    case 'codeBlock':
      return insertCodeBlock(view);
    case 'sceneBreak':
      return insertSceneBreak(view);
    default:
      return false;
  }
}

/**
 * Performs the apply Heading operation used by the Formatted markdown editing workflow.
 */
function applyHeading(view: EditorView, level: number): boolean {
  const selection = view.state.selection.main;
  const line = view.state.doc.lineAt(selection.head);
  const lineText = line.text;
  const existing = lineText.match(/^(#{1,6})\s+/);
  const removeTo = existing ? line.from + existing[0].length : line.from;
  const marker = `${'#'.repeat(Math.min(Math.max(level, 1), 6))} `;
  const insert = existing?.[1].length === level ? '' : marker;
  view.dispatch({
    changes: { from: line.from, to: removeTo, insert },
    selection: EditorSelection.cursor(selection.head + insert.length - (removeTo - line.from)),
    annotations: Transaction.userEvent.of('input.format'),
    scrollIntoView: true,
  });
  view.focus();
  return true;
}

/**
 * Performs the wrap Selection operation used by the Formatted markdown editing workflow.
 */
function wrapSelection(
  view: EditorView,
  open: string,
  close: string,
  placeholder: string,
): boolean {
  const selection = view.state.selection.main;
  const selectedText = view.state.doc.sliceString(selection.from, selection.to) || placeholder;
  const replacement = `${open}${selectedText}${close}`;
  const contentStart = selection.from + open.length;
  const contentEnd = contentStart + selectedText.length;
  view.dispatch({
    changes: { from: selection.from, to: selection.to, insert: replacement },
    selection: EditorSelection.range(contentStart, contentEnd),
    annotations: Transaction.userEvent.of('input.format'),
    scrollIntoView: true,
  });
  view.focus();
  return true;
}

/**
 * Performs the format Selected Lines operation used by the Formatted markdown editing
 * workflow.
 */
function formatSelectedLines(
  view: EditorView,
  prefixForLine: (lineText: string, index: number) => string,
): boolean {
  const selection = view.state.selection.main;
  const startLine = view.state.doc.lineAt(selection.from);
  const endLine = view.state.doc.lineAt(selection.to);
  const changes = [];
  let formattedIndex = 0;
  for (let lineNumber = startLine.number; lineNumber <= endLine.number; lineNumber += 1) {
    const line = view.state.doc.line(lineNumber);
    const leadingWhitespace = line.text.match(/^\s*/)?.[0] ?? '';
    const content = line.text.slice(leadingWhitespace.length);
    if (!content.trim()) continue;
    const prefix = prefixForLine(content, formattedIndex);
    const withoutBlockPrefix = content
      .replace(/^(#{1,6}\s+)/, '')
      .replace(/^(>\s?)/, '')
      .replace(/^([-*+]\s+\[[ xX]\]\s+)/, '')
      .replace(/^([-*+]\s+)/, '')
      .replace(/^(\d+[.)]\s+)/, '');
    const nextLine = `${leadingWhitespace}${prefix}${withoutBlockPrefix}`;
    if (nextLine !== line.text) {
      changes.push({ from: line.from, to: line.to, insert: nextLine });
    }
    formattedIndex += 1;
  }
  if (changes.length === 0) return false;
  view.dispatch({
    changes,
    annotations: Transaction.userEvent.of('input.format'),
    scrollIntoView: true,
  });
  view.focus();
  return true;
}

/**
 * Performs the apply Link operation used by the Formatted markdown editing workflow.
 */
function applyLink(view: EditorView): boolean {
  const selection = view.state.selection.main;
  const selectedText = view.state.doc.sliceString(selection.from, selection.to) || 'link text';
  const replacement = `[${selectedText}](url)`;
  const urlStart = selection.from + selectedText.length + 3;
  const urlEnd = urlStart + 3;
  view.dispatch({
    changes: { from: selection.from, to: selection.to, insert: replacement },
    selection: EditorSelection.range(urlStart, urlEnd),
    annotations: Transaction.userEvent.of('input.format'),
    scrollIntoView: true,
  });
  view.focus();
  return true;
}

/**
 * Performs the insert Code Block operation used by the Formatted markdown editing workflow.
 */
function insertCodeBlock(view: EditorView): boolean {
  const selection = view.state.selection.main;
  const selectedText = view.state.doc.sliceString(selection.from, selection.to) || 'code';
  const before = selection.from > 0 ? '\n\n' : '';
  const after = selection.to < view.state.doc.length ? '\n\n' : '';
  const insert = `${before}\`\`\`\n${selectedText}\n\`\`\`${after}`;
  const contentStart = selection.from + before.length + 4;
  const contentEnd = contentStart + selectedText.length;
  view.dispatch({
    changes: { from: selection.from, to: selection.to, insert },
    selection: EditorSelection.range(contentStart, contentEnd),
    annotations: Transaction.userEvent.of('input.format'),
    scrollIntoView: true,
  });
  view.focus();
  return true;
}

/**
 * Performs the insert Scene Break operation used by the Formatted markdown editing workflow.
 */
function insertSceneBreak(view: EditorView): boolean {
  const selection = view.state.selection.main;
  const before = selection.from > 0 ? '\n\n' : '';
  const after = selection.to < view.state.doc.length ? '\n\n' : '';
  const insert = `${before}---${after}`;
  view.dispatch({
    changes: { from: selection.from, to: selection.to, insert },
    selection: EditorSelection.cursor(selection.from + before.length + 3),
    annotations: Transaction.userEvent.of('input.format'),
    scrollIntoView: true,
  });
  view.focus();
  return true;
}
