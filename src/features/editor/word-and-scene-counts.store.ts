/**
 * Owns client-side state transitions for Word and scene counts. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { ManuscriptMetrics } from './word-and-scene-counts.types';

/**
 * Performs the count Manuscript Words operation used by the Word and scene counts workflow.
 */
export function countManuscriptWords(content: string): number {
  const matches = content.match(/[\p{L}\p{N}]+(?:['’][\p{L}\p{N}]+)*/gu);
  return matches?.length ?? 0;
}

/**
 * Performs the count Manuscript Scenes operation used by the Word and scene counts workflow.
 */
export function countManuscriptScenes(content: string): number {
  return content.split('\n').filter((line) => {
    const trimmed = line.trimStart();
    return trimmed.startsWith('# ') || trimmed.startsWith('## ');
  }).length;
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
