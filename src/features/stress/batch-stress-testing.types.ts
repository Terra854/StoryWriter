/**
 * Defines TypeScript contracts for Batch stress testing. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
import type {
  LongFormGenerationScenario,
  LongFormModelProfileInput,
} from './long-form-generation.types';

/**
 * Describes the Batch Stress Limits shape used by the Batch stress testing workflow.
 */
export interface BatchStressLimits {
  max_runs?: number | null;
  max_words_per_run?: number | null;
  max_chapters_per_run?: number | null;
}

/**
 * Describes the Batch Stress Suite shape used by the Batch stress testing workflow.
 */
export interface BatchStressSuite {
  suite_id: string;
  scenarios?: LongFormGenerationScenario[];
  scenario_paths?: string[];
  model_profiles?: LongFormModelProfileInput[];
  context_modes?: string[];
  limits?: BatchStressLimits;
}

/**
 * Describes the Batch Stress Testing Request shape used by the Batch stress testing workflow.
 */
export interface BatchStressTestingRequest {
  suite: BatchStressSuite;
  output_dir: string;
  model_service_address?: string;
}

/**
 * Describes the Batch Stress Run Summary shape used by the Batch stress testing workflow.
 */
export interface BatchStressRunSummary {
  run_id: string;
  scenario_id: string;
  model_profile: string;
  context_mode: string;
  route_mode?: string;
  route_reason?: string;
  status: string;
  quality_score: number;
  word_count: number;
  structured_response_success_rate: number;
  continuity_issues_open: number;
  run_report_path: string;
  warnings: string[];
}

/**
 * Describes the Batch Stress Testing Result shape used by the Batch stress testing workflow.
 */
export interface BatchStressTestingResult {
  suite_id: string;
  status: string;
  total_runs: number;
  completed_runs: number;
  aggregate_quality_score: number;
  structured_response_success_rate: number;
  runs: BatchStressRunSummary[];
  report_path: string;
  warnings: string[];
}
