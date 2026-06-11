/**
 * Defines shared TypeScript data contracts for Search Preferences. These contracts keep
 * feature stores, APIs, and components aligned.
 */
export interface SearchResult {
  id: string;
  targetType: string;
  targetId: string;
  title: string;
  snippet: string;
  score: number;
}

/**
 * Describes the User Preference shape used by the Search Preferences workflow.
 */
export interface UserPreference {
  theme: string;
  density: string;
  proseFont: string;
  panelVisibility: string[];
  aiProfileId?: string | null;
}
