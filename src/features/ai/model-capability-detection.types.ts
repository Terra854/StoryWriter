/**
 * Defines TypeScript contracts for Model capability detection. These shapes mirror backend
 * responses, project files, or shared UI state used by the ai code.
 */
import type { ModelProfile } from './model-connection-profiles.types';

/**
 * Describes the Detect Model Capabilities Request shape used by the Model capability detection
 * workflow.
 */
export interface DetectModelCapabilitiesRequest {
  profile_id: string;
  mock_models_response?: string | null;
  mock_chat_response?: string | null;
}

/**
 * Describes the Structured Output Probe Result shape used by the Model capability detection
 * workflow.
 */
export interface StructuredOutputProbeResult {
  readable_trials?: number;
  declared_support?: boolean | null;
  valid_trials: number;
  total_trials: number;
  recovery_required: number;
}

/**
 * Describes the Model Capability Report shape used by the Model capability detection workflow.
 */
export interface ModelCapabilityReport {
  model_profile_id: string;
  status: string;
  context_limit_observed: number | null;
  configured_context_limit?: number;
  context_limit_claimed?: number | null;
  structured_output: StructuredOutputProbeResult;
  structured_output_reliability: string;
  long_form_suitability: string;
  capability_notes: string[];
  warnings: string[];
  tested_at: string;
}

/**
 * Describes the Model Capability Detection Result shape used by the Model capability detection
 * workflow.
 */
export interface ModelCapabilityDetectionResult {
  profiles: ModelProfile[];
  active_profile_id?: string | null;
  active_profile?: ModelProfile | null;
  capability_result: ModelCapabilityReport;
}
