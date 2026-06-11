/**
 * Defines TypeScript contracts for External agent entry points. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
import type { LongFormGenerationScenario } from './long-form-generation.types';

/**
 * Describes the External Agent World Category Seed shape used by the External agent entry
 * points workflow.
 */
export interface ExternalAgentWorldCategorySeed {
  name: string;
  plural_name?: string | null;
  icon_key?: string;
  accent_color?: string;
}

/**
 * Describes the External Agent World Entry Seed shape used by the External agent entry points
 * workflow.
 */
export interface ExternalAgentWorldEntrySeed {
  category_name: string;
  name: string;
  status?: string;
  summary?: string;
  notes?: string;
}

/**
 * Describes the External Agent Chapter Seed shape used by the External agent entry points
 * workflow.
 */
export interface ExternalAgentChapterSeed {
  title: string;
  kind?: string;
  status?: string;
  content?: string;
}

/**
 * Describes the External Agent Story Seed shape used by the External agent entry points
 * workflow.
 */
export interface ExternalAgentStorySeed {
  name: string;
  kind?: string;
  status?: string;
  logline?: string;
  chapters?: ExternalAgentChapterSeed[];
}

/**
 * Describes the External Agent Fixture shape used by the External agent entry points workflow.
 */
export interface ExternalAgentFixture {
  world_categories?: ExternalAgentWorldCategorySeed[];
  world_entries?: ExternalAgentWorldEntrySeed[];
  stories?: ExternalAgentStorySeed[];
}

/**
 * Describes the External Agent Scenario shape used by the External agent entry points
 * workflow.
 */
export interface ExternalAgentScenario {
  id: string;
  name: string;
  project_name?: string;
  fixture?: ExternalAgentFixture;
  workflows?: string[];
  long_form_scenario?: LongFormGenerationScenario | null;
}

/**
 * Describes the External Agent Model Profile Input shape used by the External agent entry
 * points workflow.
 */
export interface ExternalAgentModelProfileInput {
  name: string;
  model_name: string;
}

/**
 * Describes the External Agent Harness Request shape used by the External agent entry points
 * workflow.
 */
export interface ExternalAgentHarnessRequest {
  scenario_path?: string | null;
  scenario?: ExternalAgentScenario | null;
  output_dir: string;
  model_service_address: string;
  model_profile?: ExternalAgentModelProfileInput | null;
  resume?: boolean;
  max_chapters?: number | null;
  max_words?: number | null;
}

/**
 * Describes the External Agent Created Artifacts shape used by the External agent entry points
 * workflow.
 */
export interface ExternalAgentCreatedArtifacts {
  category_ids: string[];
  entry_ids: string[];
  story_ids: string[];
  document_ids: string[];
}

/**
 * Describes the External Agent Workflow Result shape used by the External agent entry points
 * workflow.
 */
export interface ExternalAgentWorkflowResult {
  workflow: string;
  status: string;
  artifact_path?: string | null;
  summary: string;
}

/**
 * Describes the External Agent Harness Result shape used by the External agent entry points
 * workflow.
 */
export interface ExternalAgentHarnessResult {
  run_id: string;
  status: string;
  project_path: string;
  trace_path: string;
  report_path: string;
  created: ExternalAgentCreatedArtifacts;
  workflow_results: ExternalAgentWorkflowResult[];
  warnings: string[];
}

/**
 * Describes the External Agent Harness View Model shape used by the External agent entry
 * points workflow.
 */
export interface ExternalAgentHarnessViewModel {
  title: string;
  statusLabel: string;
  projectLabel: string;
  workflowLabel: string;
  reportLabel: string;
}
