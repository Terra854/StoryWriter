/** Local, bounded wording checks. A match warrants review, never automatic deletion. */
import type { SelectionAiSuggestionHunk } from './selection-ai-actions.types';

const windowSize = 1024;

/** Keep words comparable across quotation styles, typography and case. A short
 * repeated complete sentence is useful even when it is under the phrase threshold. */
function phrases(text: string) {
  const matches = new Set<string>();
  for (const sentence of text
    .normalize('NFKC')
    .toLowerCase()
    .split(/[.!?…。！？\r\n]+/u)) {
    const words = sentence.match(/[\p{L}\p{M}\p{N}]+/gu) ?? [];
    if (words.length >= 3 && words.length <= 6 && words.join('').length >= 9) {
      matches.add(words.join(' '));
    }
    // Compact CJK sentences do not require spaces between words.
    if (
      words.length === 1 &&
      /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]{5,}/u.test(words[0])
    ) {
      matches.add(words[0]);
    }
    for (let i = 0; i + 3 <= words.length; i++) {
      const three = words.slice(i, i + 3);
      if (three.join('').length >= 12) matches.add(three.join(' '));
      const four = words.slice(i, i + 4);
      if (four.length === 4 && four.join('').length >= 12) matches.add(four.join(' '));
    }
  }
  return matches;
}

/** Compare the beginning and end of long proposals separately, never inventing
 * a phrase across the skipped middle of a document-scale rewrite. */
function passagePhrases(text: string) {
  if (text.length <= 8192) return phrases(text);
  return new Set([...phrases(text.slice(0, 4096)), ...phrases(text.slice(-4096))]);
}

/** Only compare untouched prose between the pending edits. Do not warn about
 * an author's existing repetition simply because another sentence was edited. */
export function repetitionWarnings(
  content: string,
  hunk: SelectionAiSuggestionHunk,
  previous: number,
  next: number,
) {
  const added = passagePhrases(hunk.replacementText);
  if (!added.size) return [];
  for (const phrase of passagePhrases(hunk.originalText)) added.delete(phrase);
  if (!added.size) return [];
  const warnings: string[] = [];
  const neighbors = [
    ['before', content.slice(Math.max(previous, hunk.rangeStart - windowSize), hunk.rangeStart)],
    ['after', content.slice(hunk.rangeEnd, Math.min(next, hunk.rangeEnd + windowSize))],
  ];
  for (const [side, text] of neighbors) {
    let best = '';
    for (const phrase of phrases(text)) {
      if (added.has(phrase) && phrase.length > best.length) best = phrase;
    }
    if (best) {
      const label = best.length > 100 ? [...best].slice(0, 96).join('') + '…' : best;
      warnings.push(`Similar wording already appears ${side} this change — “${label}”.`);
    }
  }
  return warnings;
}
