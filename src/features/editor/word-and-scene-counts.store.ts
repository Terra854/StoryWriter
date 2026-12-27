/**
 * Owns client-side state transitions for Word and scene counts. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { parseOutline } from './outline-navigation.store';
import type { ManuscriptMetrics } from './word-and-scene-counts.types';

/**
 * Performs the count Manuscript Words operation used by the Word and scene counts workflow.
 */
export function countManuscriptWords(content: string): number {
  // Only a single internal apostrophe joins words. Count transitions instead
  // of allocating a substring array for every key in a long manuscript.
  let count = 0,
    inWord = false,
    apostrophe = false;
  const unicodeWord = /[\p{Alphabetic}\p{N}]/u;
  for (let i = 0; i < content.length; i++) {
    const code = content.charCodeAt(i);
    if (code === 39 || code === 0x2019) {
      apostrophe = inWord;
      inWord = false;
      continue;
    }
    let word = (code >= 48 && code <= 57) || ((code | 32) >= 97 && (code | 32) <= 122);
    if (code > 127) {
      const scalar = content.codePointAt(i)!;
      word = unicodeWord.test(String.fromCodePoint(scalar));
      if (scalar > 0xffff) i++;
    }
    if (word && !inWord && !apostrophe) count++;
    inWord = word;
    apostrophe = false;
  }
  return count;
}

/**
 * Performs the count Manuscript Scenes operation used by the Word and scene counts workflow.
 */
export function countManuscriptScenes(content: string): number {
  return parseOutline(content).scenes.length;
}

/**
 * Performs the manuscript Line Column At operation used by the Word and scene counts workflow.
 */
export function manuscriptLineColumnAt(
  content: string,
  cursorOffset: number,
): Pick<ManuscriptMetrics, 'line' | 'column'> {
  const boundedOffset = Math.max(0, Math.min(cursorOffset, content.length));
  let line = 1;
  let column = 1;

  for (let index = 0; index < boundedOffset; index += 1) {
    if (content[index] === '\n') {
      line += 1;
      column = 1;
    } else {
      column += 1;
    }
  }

  return { line, column };
}

/**
 * Performs the calculate Manuscript Metrics operation used by the Word and scene counts
 * workflow.
 */
export function calculateManuscriptMetrics(
  content: string,
  cursorOffset = content.length,
): ManuscriptMetrics {
  return {
    wordCount: countManuscriptWords(content),
    sceneCount: countManuscriptScenes(content),
    ...manuscriptLineColumnAt(content, cursorOffset),
  };
}
