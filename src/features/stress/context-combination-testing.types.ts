/**
 * Defines TypeScript contracts for Context combination testing. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
import type {
  LongFormContextCombination,
  LongFormGenerationScenario,
  LongFormModelProfileInput,
} from './long-form-generation.types';

/**
 * Describes the Context Combination Testing Request shape used by the Context combination
 * testing workflow.
 */
export interface ContextCombinationTestingRequest {
  scenario_path?: string | null;
  scenario?: LongFormGenerationScenario | null;
  output_dir: string;
  model_service_address?: string;
  model_profile?: LongFormModelProfileInput | null;
  combinations?: LongFormContextCombination[];
  max_chapters?: number | null;
  max_words?: number | null;
}

/**
 * Describes the Context Combination Run shape used by the Context combination testing
 * workflow.
 */
export interface ContextCombinationRun {
  combination_name: string;
  context_mode: string;
  run_id: string;
  route_mode?: string;
  route_reason?: string;
  status: string;
  quality_score: number;
  continuity_issues_open: number;
  word_count: number;
  included_context: string[];
  run_report_path: string;
  evaluation_path: string;
  warnings: string[];
}

/**
 * Describes the Context Combination Testing Result shape used by the Context combination
 * testing workflow.
 */
export interface ContextCombinationTestingResult {
  scenario_id: string;
  status: string;
  total_combinations: number;
  completed_runs: number;
  best_context_mode: string;
  best_run_id: string;
  best_quality_score: number;
  runs: ContextCombinationRun[];
  report_path: string;
  warnings: string[];
}
