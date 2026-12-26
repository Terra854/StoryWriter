/**
 * Defines TypeScript contracts for Model connection profiles. These shapes mirror backend
 * responses, project files, or shared UI state used by the ai code.
 */
export interface TemperatureDefaults {
  drafting: number;
  editing: number;
  analysis: number;
}

/**
 * Describes the Model Profile shape used by the Model connection profiles workflow.
 */
export interface ModelProfile {
  id: string;
  name: string;
  model_service_address: string;
  model_name: string;
  request_mode: string;
  context_limit: number;
  has_credential?: boolean;
  credential_storage?: 'none' | 'native' | 'session' | 'migration_pending' | 'unavailable';
  temperature_defaults: TemperatureDefaults;
  decomposition_enabled?: boolean;
  /**
   * Legacy persisted setting retained only so older app settings can be read.
   * New UI saves large-task decomposition behavior through `decomposition_enabled`.
   */
  broad_rewrite_strategy?: string;
  supports_json_response_format?: boolean;
  structured_output_reliability: string;
  long_form_suitability: string;
  capability_notes: string[];
  capability_warnings?: string[];
  compatibility_status: string;
  created_at: string;
  updated_at: string;
  last_tested_at?: string | null;
}

/**
 * Describes the Model Profile Draft shape used by the Model connection profiles workflow.
 */
export interface ModelProfileDraft {
  id?: string | null;
  name: string;
  model_service_address: string;
  model_name: string;
  request_mode: string;
  context_limit: number;
  /** Only held until a user-confirmed replacement is submitted. */
  api_key?: string | null;
  credentialAction?: 'keep' | 'replace' | 'clear';
  sessionOnly?: boolean;
  temperature_defaults: TemperatureDefaults;
  decomposition_enabled: boolean;
  supports_json_response_format: boolean;
}

/**
 * Describes the Model Profile Test Result shape used by the Model connection profiles
 * workflow.
 */
export interface ModelProfileTestResult {
  profile_id: string;
  status: string;
  message: string;
  tested_at: string;
  model_count: number;
  warnings: string[];
}

/**
 * Describes the Model Profiles Result shape used by the Model connection profiles workflow.
 */
export interface ModelProfilesResult {
  profiles: ModelProfile[];
  active_profile_id?: string | null;
  active_profile?: ModelProfile | null;
  test_result?: ModelProfileTestResult | null;
}
