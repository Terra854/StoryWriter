/**
 * Wraps Tauri command calls for Long form generation. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  LongFormGenerationRequest,
  LongFormGenerationResult,
} from './long-form-generation.types';

/**
 * Performs the run Long Form Generation Harness operation used by the Long form generation
 * workflow.
 */
export function runLongFormGenerationHarness(
  request: LongFormGenerationRequest,
): Promise<LongFormGenerationResult> {
  return invokeCommand<LongFormGenerationResult>('run_long_form_generation_harness', {
    request,
  });
}
