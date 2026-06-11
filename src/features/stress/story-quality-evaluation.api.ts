/**
 * Wraps Tauri command calls for Story quality evaluation. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  StoryQualityEvaluationRequest,
  StoryQualityEvaluationResult,
} from './story-quality-evaluation.types';

/**
 * Performs the evaluate Story Quality operation used by the Story quality evaluation workflow.
 */
export function evaluateStoryQuality(
  request: StoryQualityEvaluationRequest,
): Promise<StoryQualityEvaluationResult> {
  return invokeCommand<StoryQualityEvaluationResult>('evaluate_story_quality', {
    request,
  });
}
