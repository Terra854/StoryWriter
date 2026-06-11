/**
 * Defines TypeScript contracts for Multi pass refinement runs. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
import type {
  LongFormGenerationScenario,
  LongFormModelProfileInput,
} from './long-form-generation.types';

/**
 * Describes the Multi Pass Refinement Request shape used by the Multi pass refinement runs
 * workflow.
 */
export interface MultiPassRefinementRequest {
  scenario_path?: string | null;
  scenario?: LongFormGenerationScenario | null;
  output_dir: string;
  model_service_address?: string;
  model_profile?: LongFormModelProfileInput | null;
  max_passes?: number | null;
  min_quality_delta?: number | null;
  max_chapters?: number | null;
  max_words?: number | null;
}

/**
 * Describes the Refinement Adjustment shape used by the Multi pass refinement runs workflow.
 */
export interface RefinementAdjustment {
  pass_number: number;
  changed_dimension: string;
  previous_strategy: string;
  new_strategy: string;
  reason: string;
}

/**
 * Describes the Multi Pass Refinement Pass shape used by the Multi pass refinement runs
 * workflow.
 */
export interface MultiPassRefinementPass {
  pass_number: number;
  run_id: string;
  status: string;
  route_label: string;
  route_mode?: string;
  route_reason?: string;
  quality_score: number;
  continuity_issues_open: number;
  run_report_path: string;
  adjustments_applied: RefinementAdjustment[];
}

/**
 * Describes the Multi Pass Refinement Result shape used by the Multi pass refinement runs
 * workflow.
 */
export interface MultiPassRefinementResult {
  scenario_id: string;
  status: string;
  total_passes: number;
  completed_passes: number;
  baseline_run_id: string;
  final_run_id: string;
  baseline_quality_score: number;
  final_quality_score: number;
  quality_delta: number;
  passes: MultiPassRefinementPass[];
  adjustments: RefinementAdjustment[];
  report_path: string;
  warnings: string[];
}
