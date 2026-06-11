/**
 * Wraps Tauri command calls for External agent entry points. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ExternalAgentHarnessRequest,
  ExternalAgentHarnessResult,
} from './external-agent-entry-points.types';

/**
 * Performs the run External Agent Harness operation used by the External agent entry points
 * workflow.
 */
export function runExternalAgentHarness(
  request: ExternalAgentHarnessRequest,
): Promise<ExternalAgentHarnessResult> {
  return invokeCommand<ExternalAgentHarnessResult>('run_external_agent_harness', {
    request,
  });
}
