/** Inspect the final, combined manuscript locally. No neighboring text enters a model request. */
import type {
  SelectionAiSuggestion,
  SelectionAiSuggestionHunk,
} from './selection-ai-actions.types';

/** A provider cannot supply or acknowledge the local review through a JSON field. */
export const joinedReview = Symbol('reviewed replacement boundaries');

/** Surrounding text is bounded on each side and includes any adjacent proposed edits. */
export interface JoinedReplacement {
  id: string;
  before: string;
  replacement: string;
  after: string;
  warnings: string[];
  correction?: string;
}

const word = /[\p{L}\p{N}\p{M}]/u;
const punctuation = /[.,!?;:…。，！？、；：؟،۔]/u;
const quote = /["'“”‘’«»‹›「」『』]/u;
const edgeMark = /[.,!?;:…。，！？、；：؟،۔"'“”‘’«»‹›「」『』]/u;

/** Take one complete Unicode character, without copying the rest of a large passage. */
function edge(text: string, left: boolean) {
  return left ? (text.match(/^./su)?.[0] ?? '') : (text.slice(-2).match(/.$/su)?.[0] ?? '');
}

/** Find exact overlapping punctuation runs, including paired dialogue marks and ellipses.
 * Ambiguous combinations get a warning only. The writer can keep the literal proposal. */
function overlap(left: string, right: string) {
  let n = Math.min(left.length, right.length, 12);
  while (n > 0) {
    const run = right.slice(0, n);
    if (left.endsWith(run) && [...run].every((mark) => edgeMark.test(mark))) return run;
    n--;
  }
  return '';
}

/** A repeated closing quote can be separated by a *different* sentence mark, as
 * when a proposed question replaces words inside already punctuated dialogue. */
function endsInQuote(text: string, start: boolean) {
  const near = start ? text.slice(0, 12) : text.slice(-12);
  const chars = [...near];
  for (const mark of start ? chars : chars.reverse()) {
    if (quote.test(mark)) return true;
    if (!punctuation.test(mark)) return false;
  }
  return false;
}

/** Compare *new* joins with the original. An existing word fragment or abbreviation
 * is not itself a reason to add spaces or remove punctuation. */
function inspect(
  hunk: SelectionAiSuggestionHunk,
  before: string,
  after: string,
): JoinedReplacement {
  const { id, replacementText: replacement, originalText: original } = hunk;
  const warnings: string[] = [];
  let trimStart = 0;
  let trimEnd = 0;
  let prefix = '';
  let suffix = '';
  for (const left of [true, false]) {
    const outside = edge(left ? before : after, !left);
    const proposed = edge(replacement, left);
    const prior = edge(original, left);
    if (!outside) continue;
    const side = left ? 'start' : 'end';
    const lostSpace = /\s/u.test(prior) && !/\s/u.test(proposed) && !/\s/u.test(outside);
    const joinedWords = word.test(outside) && word.test(proposed) && !word.test(prior);
    if (lostSpace || joinedWords) {
      warnings.push(
        joinedWords ? `Words may run together at the ${side}.` : `Missing spacing at the ${side}.`,
      );
      // Preserve exact selected tabs, newlines and spaces when offering to restore them.
      const spacing = original.match(left ? /^\s+/u : /\s+$/u)?.[0] ?? ' ';
      if (left) prefix = spacing;
      else suffix = spacing;
      continue;
    }
    const repeated = left ? overlap(before, replacement) : overlap(replacement, after);
    const oldRun = left ? overlap(before, original) : overlap(original, after);
    const markPair = punctuation.test(outside) && punctuation.test(proposed);
    const quotePair =
      endsInQuote(left ? before : after, !left) &&
      endsInQuote(replacement, left) &&
      !endsInQuote(original, left);
    if ((!repeated || repeated === oldRun) && (!(markPair || quotePair) || proposed === prior))
      continue;
    warnings.push(
      quotePair || quote.test(repeated)
        ? `Check the quotation marks at the ${side}.`
        : `Check the punctuation at the ${side}.`,
    );
    if (left) trimStart = repeated.length;
    else trimEnd = repeated.length;
  }
  const candidate = prefix + replacement.slice(trimStart, replacement.length - trimEnd) + suffix;
  const correction =
    candidate.trim() && candidate !== original && candidate !== replacement ? candidate : undefined;
  return { id, before, replacement, after, warnings, correction };
}

/** Carry only the joined edges, including intervening replacements. A one-word edit
 * in a large chapter should not copy the whole manuscript to preview its neighbors.
 * The extra code unit on each side keeps surrogate pairs whole when clipping. */
export function inspectReplacements(content: string, suggestion: SelectionAiSuggestion) {
  const radius = 48;
  const limit = radius + 1;
  let cursor = 0;
  let tail = '';
  const left = suggestion.hunks.map((hunk) => {
    const gap = content.slice(Math.max(cursor, hunk.rangeStart - limit), hunk.rangeStart);
    const before = (tail + gap).slice(-limit);
    tail = (before + hunk.replacementText.slice(-limit)).slice(-limit);
    cursor = hunk.rangeEnd;
    return before;
  });
  const rows: JoinedReplacement[] = [];
  cursor = content.length;
  let head = '';
  for (let i = suggestion.hunks.length - 1; i >= 0; i--) {
    const hunk = suggestion.hunks[i];
    const gap = content.slice(hunk.rangeEnd, Math.min(cursor, hunk.rangeEnd + limit));
    const after = (gap + head).slice(0, limit);
    head = (hunk.replacementText.slice(0, limit) + after).slice(0, limit);
    cursor = hunk.rangeStart;
    const before = left[i];
    const start = before.length > radius && !/[\uDC00-\uDFFF]/.test(before.charAt(1)) ? 1 : 0;
    const end = /[\uD800-\uDBFF]/.test(after.charAt(radius - 1)) ? limit : radius;
    rows[i] = inspect(hunk, before.slice(start), after.slice(0, end));
  }
  return rows;
}
