/**
 * Wraps Tauri command calls for Long run interruption and resume. Keeping backend invocations
 * here makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  LongRunResumeRequest,
  LongRunResumeResult,
} from './long-run-interruption-and-resume.types';

/**
 * Performs the resume Long Run operation used by the Long run interruption and resume
 * workflow.
 */
export function resumeLongRun(request: LongRunResumeRequest): Promise<LongRunResumeResult> {
  return invokeCommand<LongRunResumeResult>('resume_long_run', { request });
}
