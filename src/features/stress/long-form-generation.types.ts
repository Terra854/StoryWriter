/**
 * Defines TypeScript contracts for Long form generation. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
export interface LongFormScenarioFixture {
  mode: string;
  seed: string;
  required_categories: string[];
  intentional_contradictions: number;
}

/**
 * Describes the Long Form Context Combination shape used by the Long form generation workflow.
 */
export interface LongFormContextCombination {
  name: string;
  mode: string;
}

/**
 * Describes the Long Form Story Plan shape used by the Long form generation workflow.
 */
export interface LongFormStoryPlan {
  title: string;
  premise: string;
  chapter_titles: string[];
}

/**
 * Describes the Long Form Generation Scenario shape used by the Long form generation workflow.
 */
export interface LongFormGenerationScenario {
  id: string;
  name: string;
  genre: string;
  target_length_words: number;
  story_count: number;
  worldbuilding_density: string;
  timeline_complexity: string;
  fixture: LongFormScenarioFixture;
  workflows: string[];
  context_combinations: LongFormContextCombination[];
  evaluation_goals: string[];
  story_plan?: LongFormStoryPlan | null;
}

/**
 * Describes the Long Form Model Profile Input shape used by the Long form generation workflow.
 */
export interface LongFormModelProfileInput {
  name: string;
  model_name: string;
  decomposition_enabled?: boolean;
  broad_rewrite_strategy?: string;
  context_limit?: number;
}

/**
 * Describes the Long Form Generation Request shape used by the Long form generation workflow.
 */
export interface LongFormGenerationRequest {
  scenario_path?: string | null;
  scenario?: LongFormGenerationScenario | null;
  output_dir: string;
  model_service_address: string;
  model_profile?: LongFormModelProfileInput | null;
  resume?: boolean;
  max_chapters?: number | null;
  max_words?: number | null;
}

/**
 * Describes the Long Form Run Outputs shape used by the Long form generation workflow.
 */
export interface LongFormRunOutputs {
  manuscript_paths: string[];
  trace_path: string;
  evaluation_path: string;
  compatibility_report_path: string;
  run_report_path: string;
}

/**
 * Describes the Long Form Run Summary shape used by the Long form generation workflow.
 */
export interface LongFormRunSummary {
  word_count: number;
  chapters: number;
  structured_response_success_rate: number | null;
  quality_score: number;
  continuity_issues_open: number;
}

/**
 * Describes the Long Form Run Status shape used by the Long form generation workflow.
 */
export interface LongFormRunStatus {
  run_id: string;
  status: string;
  current_step: string;
  completed_steps: number;
  total_steps: number;
  current_document_id?: string | null;
  word_count_generated: number;
  last_trace_id?: string | null;
  can_resume: boolean;
}

/**
 * Describes the Long Form Run Step shape used by the Long form generation workflow.
 */
export interface LongFormRunStep {
  id: string;
  label: string;
  status: string;
  artifact_path?: string | null;
}

/**
 * Describes the Stress Harness Phase Artifact shape used by the Long form generation workflow.
 */
export interface StressHarnessPhaseArtifact {
  phase_id: string;
  artifact_path: string;
  summary: string;
}

/**
 * Describes the Stress Harness Phase Trace shape used by the Long form generation workflow.
 */
export interface StressHarnessPhaseTrace {
  phase_id: string;
  phase_label: string;
  route_mode: string;
  status: string;
  elapsed_task_ms?: number;
  elapsed_overall_ms?: number;
  artifact_path?: string | null;
  safe_resume_point?: string | null;
  changed_dimension?: string | null;
  summary: string;
}

/**
 * Describes the Stress Harness Aggregation Summary shape used by the Long form generation
 * workflow.
 */
export interface StressHarnessAggregationSummary {
  finding_count: number;
  high_count: number;
  warning_count: number;
  info_count: number;
  duplicate_findings_removed: number;
  summary: string;
}

/**
 * Describes the Stress Harness Resume Point shape used by the Long form generation workflow.
 */
export interface StressHarnessResumePoint {
  step_id: string;
  phase_id: string;
  artifact_path: string;
}

/**
 * Describes the Long Form Context Choice shape used by the Long form generation workflow.
 */
export interface LongFormContextChoice {
  step_id: string;
  document_id: string;
  context_mode: string;
  included: string[];
  reason: string;
}

/**
 * Describes the Long Form Quality Finding shape used by the Long form generation workflow.
 */
export interface LongFormQualityFinding {
  id: string;
  severity: 'High' | 'Warning' | 'Info' | string;
  category: string;
  message: string;
  document_id: string;
}

/**
 * Describes the Long Form Generation Result shape used by the Long form generation workflow.
 */
export interface LongFormGenerationResult {
  /** Missing provenance denotes an unverified legacy report. */
  schema_version?: number;
  mode?: 'synthetic' | 'replay' | 'live' | null;
  live_calls?: number;
  recorded_replies?: number;
  run_id: string;
  status: string;
  route_mode?: string;
  route_reason?: string;
  project_path: string;
  outputs: LongFormRunOutputs;
  summary: LongFormRunSummary;
  run_status: LongFormRunStatus;
  steps: LongFormRunStep[];
  phase_trace?: StressHarnessPhaseTrace[];
  phase_artifacts?: StressHarnessPhaseArtifact[];
  aggregation_summary?: StressHarnessAggregationSummary;
  safe_resume_point?: StressHarnessResumePoint | null;
  context_choices: LongFormContextChoice[];
  quality_findings: LongFormQualityFinding[];
  warnings: string[];
}

/**
 * Describes the Long Form Harness View Model shape used by the Long form generation workflow.
 */
export interface LongFormHarnessViewModel {
  title: string;
  statusLabel: string;
  artifactLabel: string;
  contextLabel: string;
  qualityLabel: string;
  routeLabel: string;
  currentPhaseLabel: string;
  elapsedLabel: string;
  safeResumeLabel: string;
  canOpenReport: boolean;
}
