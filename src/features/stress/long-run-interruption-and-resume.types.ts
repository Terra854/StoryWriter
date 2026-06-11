/**
 * Defines TypeScript contracts for Long run interruption and resume. These shapes mirror
 * backend responses, project files, or shared UI state used by the stress code.
 */
import type { LongFormGenerationResult } from './long-form-generation.types';

/**
 * Describes the Long Run Resume Request shape used by the Long run interruption and resume
 * workflow.
 */
export interface LongRunResumeRequest {
  output_dir?: string;
  run_id?: string | null;
  run_report_path?: string | null;
}

/**
 * Describes the Long Run Resume Result shape used by the Long run interruption and resume
 * workflow.
 */
export interface LongRunResumeResult {
  status: string;
  run_id: string;
  resumed_from_step: string;
  completed_steps: number;
  total_steps: number;
  run_report_path: string;
  run?: LongFormGenerationResult | null;
  warnings: string[];
}
