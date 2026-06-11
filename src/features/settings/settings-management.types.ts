/**
 * Defines TypeScript contracts for Settings management. These shapes mirror backend responses,
 * project files, or shared UI state used by the settings code.
 */
export type SettingsValue = string | number | boolean | null | string[];

/**
 * Names the Settings Values contract so related code can share one typed shape.
 */
export type SettingsValues = Record<string, SettingsValue>;

/**
 * Describes the App Settings shape used by the Settings management workflow.
 */
export interface AppSettings {
  ai_endpoint_url: string;
  active_theme: string;
  last_project_path: string | null;
  values: SettingsValues;
}

/**
 * Describes the Settings Response shape used by the Settings management workflow.
 */
export interface SettingsResponse {
  settings: AppSettings;
  warnings: string[];
}
