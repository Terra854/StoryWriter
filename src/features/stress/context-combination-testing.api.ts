/**
 * Wraps Tauri command calls for Context combination testing. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ContextCombinationTestingRequest,
  ContextCombinationTestingResult,
} from './context-combination-testing.types';

/**
 * Performs the run Context Combination Testing operation used by the Context combination
 * testing workflow.
 */
export function runContextCombinationTesting(
  request: ContextCombinationTestingRequest,
): Promise<ContextCombinationTestingResult> {
  return invokeCommand<ContextCombinationTestingResult>('run_context_combination_testing', {
    request,
  });
}
