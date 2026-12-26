/**
 * Defines TypeScript contracts for Quality regression tracking. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
export interface QualityRegressionTrackingRequest {
  baseline_run_report_path: string;
  candidate_run_report_path: string;
  output_dir?: string;
}

/**
 * Describes the Quality Regression shape used by the Quality regression tracking workflow.
 */
export interface QualityRegression {
  dimension: string;
  severity: string;
  message: string;
}

/**
 * Describes the Quality Regression Tracking Result shape used by the Quality regression
 * tracking workflow.
 */
export interface QualityRegressionTrackingResult {
  status: string;
  baseline_run_id: string;
  candidate_run_id: string;
  baseline_route_mode?: string;
  candidate_route_mode?: string;
  quality_score_delta: number;
  continuity_delta: number;
  mode?: 'synthetic' | 'replay' | 'live' | null;
  format_reliability_delta: number | null;
  regressions: QualityRegression[];
  summary: string;
  report_path?: string | null;
  warnings: string[];
}
