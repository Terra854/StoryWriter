/**
 * Defines TypeScript contracts for Generated test project fixtures. These shapes mirror
 * backend responses, project files, or shared UI state used by the stress code.
 */
import type {
  LongFormGenerationScenario,
  LongFormModelProfileInput,
} from './long-form-generation.types';

/**
 * Describes the Generated Test Project Fixture Request shape used by the Generated test
 * project fixtures workflow.
 */
export interface GeneratedTestProjectFixtureRequest {
  scenario_path?: string | null;
  scenario?: LongFormGenerationScenario | null;
  output_dir: string;
  model_service_address?: string;
  model_profile?: LongFormModelProfileInput | null;
  max_chapters?: number | null;
  max_words?: number | null;
}

/**
 * Describes the Generated Test Project Fixture Result shape used by the Generated test project
 * fixtures workflow.
 */
export interface GeneratedTestProjectFixtureResult {
  status: string;
  scenario_id: string;
  project_path: string;
  story_count: number;
  document_count: number;
  world_category_count: number;
  world_entry_count: number;
  run_report_path: string;
  trace_path: string;
  warnings: string[];
}

/**
 * Describes the Generated Fixture View Model shape used by the Generated test project fixtures
 * workflow.
 */
export interface GeneratedFixtureViewModel {
  statusLabel: string;
  projectLabel: string;
  contentLabel: string;
  reportLabel: string;
}
