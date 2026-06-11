/**
 * Wraps Tauri command calls for Project search. Keeping backend invocations here makes payload
 * changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  ProjectSearchFilters,
  ProjectSearchRequest,
  ProjectSearchResponse,
  SearchFilterOptions,
  SearchLoadedDocument,
} from './project-search.types';

/**
 * Performs the empty Project Search Filters operation used by the Project search workflow.
 */
export function emptyProjectSearchFilters(): ProjectSearchFilters {
  return {
    contentTypes: [],
    storyIds: [],
    categoryIds: [],
    statuses: [],
  };
}

/**
 * Performs the search Project operation used by the Project search workflow.
 */
export function searchProject(
  projectPath: string,
  input: ProjectSearchRequest,
): Promise<ProjectSearchResponse> {
  return invokeCommand<ProjectSearchResponse>('search_project', {
    request: {
      project_path: projectPath,
      query: input.query,
      limit: input.limit ?? 50,
      filters: filtersToBackend(input.filters),
      loaded_documents: (input.loadedDocuments ?? []).map(loadedDocumentToBackend),
    },
  });
}

/**
 * Performs the load Project Search Filters operation used by the Project search workflow.
 */
export function loadProjectSearchFilters(projectPath: string): Promise<SearchFilterOptions> {
  return invokeCommand<SearchFilterOptions>('search_filters', {
    request: { project_path: projectPath },
  });
}

/**
 * Performs the filters To Backend operation used by the Project search workflow.
 */
function filtersToBackend(filters: ProjectSearchFilters) {
  return {
    content_types: filters.contentTypes,
    story_ids: filters.storyIds,
    category_ids: filters.categoryIds,
    statuses: filters.statuses,
  };
}

/**
 * Performs the loaded Document To Backend operation used by the Project search workflow.
 */
function loadedDocumentToBackend(document: SearchLoadedDocument) {
  return {
    story_id: document.storyId,
    document_id: document.documentId,
    title: document.title,
    content: document.content,
    target_type: document.targetType,
  };
}
