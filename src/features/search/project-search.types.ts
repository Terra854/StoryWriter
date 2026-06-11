/**
 * Defines TypeScript contracts for Project search. These shapes mirror backend responses,
 * project files, or shared UI state used by the search code.
 */
export type SearchContentType = 'manuscript' | 'world_entry';

/**
 * Describes the Project Search Filters shape used by the Project search workflow.
 */
export interface ProjectSearchFilters {
  contentTypes: SearchContentType[];
  storyIds: string[];
  categoryIds: string[];
  statuses: string[];
}

/**
 * Describes the Search Loaded Document shape used by the Project search workflow.
 */
export interface SearchLoadedDocument {
  storyId: string;
  documentId: string;
  title: string;
  content: string;
  targetType?: SearchContentType;
}

/**
 * Describes the Project Search Request shape used by the Project search workflow.
 */
export interface ProjectSearchRequest {
  query: string;
  filters: ProjectSearchFilters;
  limit?: number;
  loadedDocuments?: SearchLoadedDocument[];
}

/**
 * Describes the Project Search Result shape used by the Project search workflow.
 */
export interface ProjectSearchResult {
  id: string;
  targetType: SearchContentType;
  targetId: string;
  storyId: string | null;
  documentId: string | null;
  entryId: string | null;
  categoryId: string | null;
  status: string | null;
  title: string;
  sourceLabel: string;
  snippet: string;
  line: number | null;
  matchStart: number | null;
  matchEnd: number | null;
  openTargetId: string;
  isOpenEditorVersion: boolean;
  score: number;
}

/**
 * Describes the Project Search Response shape used by the Project search workflow.
 */
export interface ProjectSearchResponse {
  query: string;
  resultCount: number;
  results: ProjectSearchResult[];
  filters: ProjectSearchFilters;
}

/**
 * Describes the Search Filter Option shape used by the Project search workflow.
 */
export interface SearchFilterOption {
  id: string;
  label: string;
  count: number;
}

/**
 * Describes the Search Filter Options shape used by the Project search workflow.
 */
export interface SearchFilterOptions {
  contentTypes: SearchFilterOption[];
  stories: SearchFilterOption[];
  categories: SearchFilterOption[];
  statuses: SearchFilterOption[];
}
