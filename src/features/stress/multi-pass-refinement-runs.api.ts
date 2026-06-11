/**
 * Wraps Tauri command calls for Multi pass refinement runs. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  MultiPassRefinementRequest,
  MultiPassRefinementResult,
} from './multi-pass-refinement-runs.types';

/**
 * Performs the run Multi Pass Refinement operation used by the Multi pass refinement runs
 * workflow.
 */
export function runMultiPassRefinement(
  request: MultiPassRefinementRequest,
): Promise<MultiPassRefinementResult> {
  return invokeCommand<MultiPassRefinementResult>('run_multi_pass_refinement', { request });
}
