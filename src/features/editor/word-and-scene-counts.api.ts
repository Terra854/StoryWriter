/**
 * Wraps Tauri command calls for Word and scene counts. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  WordAndSceneCountsRequest,
  WordAndSceneCountsResponse,
} from './word-and-scene-counts.types';

/**
 * Performs the get Word And Scene Counts operation used by the Word and scene counts workflow.
 */
export function getWordAndSceneCounts(
  request: WordAndSceneCountsRequest,
): Promise<WordAndSceneCountsResponse> {
  return invokeCommand<WordAndSceneCountsResponse>('word_and_scene_counts', { request });
}
