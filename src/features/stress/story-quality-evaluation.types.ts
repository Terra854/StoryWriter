/**
 * Defines TypeScript contracts for Story quality evaluation. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
import type {
  LongFormModelProfileInput,
  StressHarnessAggregationSummary,
  StressHarnessPhaseArtifact,
  StressHarnessPhaseTrace,
  StressHarnessResumePoint,
} from './long-form-generation.types';

/**
 * Describes the Story Quality Document Input shape used by the Story quality evaluation
 * workflow.
 */
export interface StoryQualityDocumentInput {
  document_id: string;
  title?: string;
  content: string;
}

/**
 * Describes the Story Quality Evaluation Request shape used by the Story quality evaluation
 * workflow.
 */
export interface StoryQualityEvaluationRequest {
  run_id?: string;
  rubric_version?: string;
  evaluator_type?: string;
  output_dir?: string;
  genre?: string;
  evaluation_goals?: string[];
  model_profile?: LongFormModelProfileInput | null;
  documents: StoryQualityDocumentInput[];
}

/**
 * Describes the Story Quality Metric shape used by the Story quality evaluation workflow.
 */
export interface StoryQualityMetric {
  document_id: string;
  word_count: number;
  paragraph_count: number;
  dialogue_count: number;
  sensory_detail_hits: number;
  concrete_action_hits: number;
  repeated_line_count: number;
}

/**
 * Describes the Story Quality Scores shape used by the Story quality evaluation workflow.
 */
export interface StoryQualityScores {
  narrative_coherence: number | null;
  character_consistency: number | null;
  voice: number | null;
  pacing: number | null;
  scene_craft: number | null;
  emotional_believability: number | null;
  continuity: number | null;
  prose_quality: number | null;
  response_format_adherence: number;
}

/**
 * Describes the Story Quality Finding shape used by the Story quality evaluation workflow.
 */
export interface StoryQualityFinding {
  id: string;
  severity: 'High' | 'Warning' | 'Info' | string;
  dimension: string;
  document_id: string;
  kind: 'strength' | 'weakness' | string;
  location_hint: string;
  message: string;
  suggested_improvement: string;
}

/**
 * Describes the Story Quality Evaluation Result shape used by the Story quality evaluation
 * workflow.
 */
export interface StoryQualityEvaluationResult {
  run_id: string;
  status: string;
  route_mode?: string;
  route_reason?: string;
  rubric_version: string;
  evaluator_type: string;
  overall_score: number;
  scores: StoryQualityScores;
  findings: StoryQualityFinding[];
  metrics: StoryQualityMetric[];
  summary: string;
  report_path?: string | null;
  phase_trace?: StressHarnessPhaseTrace[];
  phase_artifacts?: StressHarnessPhaseArtifact[];
  aggregation_summary?: StressHarnessAggregationSummary;
  safe_resume_point?: StressHarnessResumePoint | null;
  warnings: string[];
}

/**
 * Describes the Story Quality Evaluation View Model shape used by the Story quality evaluation
 * workflow.
 */
export interface StoryQualityEvaluationViewModel {
  title: string;
  statusLabel: string;
  scoreLabel: string;
  findingsLabel: string;
  reportLabel: string;
  routeLabel: string;
  currentPhaseLabel: string;
  elapsedLabel: string;
  safeResumeLabel: string;
}
