/**
 * Wraps Tauri command calls for Batch stress testing. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  BatchStressTestingRequest,
  BatchStressTestingResult,
} from './batch-stress-testing.types';

/**
 * Performs the run Batch Stress Testing operation used by the Batch stress testing workflow.
 */
export function runBatchStressTesting(
  request: BatchStressTestingRequest,
): Promise<BatchStressTestingResult> {
  return invokeCommand<BatchStressTestingResult>('run_batch_stress_testing', { request });
}
