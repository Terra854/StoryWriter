/**
 * Wraps Tauri command calls for Project search. Keeping backend invocations here makes payload
 * changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type { EvidenceAnchor, EvidenceValidation, SourceDependency } from './story-memory.types';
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
  const pageSize = input.limit ?? 20;
  const overlays = input.loadedDocuments ?? [];
  return invokeCommand<StorySearchPage>('search_story_memory', {
    ...(input.requestId ? { requestId: input.requestId } : {}),
    request: {
      project_path: projectPath,
      query: input.query,
      page: input.page ?? 1,
      page_size: pageSize,
      current_story_id: input.currentStoryId ?? null,
      ...(input.semantic ? { semantic: true, verify_open_chapters: true } : {}),
      temporal: input.temporal ?? { mode: 'research' },
      ...(input.temporal?.mode === 'scene' ? { strict_scene: input.strictScene ?? true } : {}),
      filters: filtersToBackend(input.filters),
      loaded_documents: overlays.map(loadedDocumentToBackend),
    },
  }).then(({ results, total, page, coverage }) => ({
    query: input.query,
    resultCount: results.length,
    total,
    page,
    coverage,
    filters: input.filters,
    results: results.map(({ anchor, reason, snippet, score }) => {
      const { source, title, story_name, field, start, end } = anchor;
      const { document_id, story_id, kind } = source;
      const tabId =
        kind === 'manuscript'
          ? story_id + ':' + document_id
          : (kind === 'timeline_event' ? 'timeline-event:' : 'world-entry:') + document_id;
      return {
        anchor,
        reason,
        title,
        snippet,
        score,
        id: JSON.stringify([source, field, start, end]),
        targetType: kind,
        targetId: document_id,
        storyId: story_id,
        documentId: kind === 'manuscript' ? document_id : null,
        entryId: kind === 'world_entry' || kind === 'world_fact' ? document_id : null,
        categoryId: null,
        status: null,
        sourceLabel: story_name || kind.replace(/_/g, ' '),
        line: null,
        matchStart: start,
        matchEnd: end,
        openTargetId: tabId,
        isOpenEditorVersion:
          (field === 'body' || field === 'title') &&
          overlays.some(
            (d) =>
              d.documentId === document_id &&
              (kind === 'manuscript'
                ? d.storyId === story_id
                : kind === 'world_entry' && d.targetType === 'world_entry'),
          ),
      };
    }),
  }));
}

/** Release a running occurrence search as soon as its input is superseded. */
export function cancelProjectSearch(requestId: string) {
  return invokeCommand<void>('cancel_story_search', { requestId });
}

/** The native page uses anchors as the sole authority for identity and location. */
interface StorySearchPage {
  results: Array<{ anchor: EvidenceAnchor; reason: string; snippet: string; score: number }>;
  total: number;
  page: number;
  coverage: { searched: number; failed: string[] };
}

/** Check the latest open edits, including deliberately blank buffers, before a jump or action. */
export function validateStoryEvidence(
  projectPath: string,
  anchors: EvidenceAnchor[],
  dependencies: SourceDependency[] = [],
  loadedDocuments: SearchLoadedDocument[] = [],
): Promise<EvidenceValidation> {
  return invokeCommand<EvidenceValidation>('validate_story_evidence', {
    request: {
      project_path: projectPath,
      anchors,
      dependencies,
      loaded_documents: loadedDocuments.map(loadedDocumentToBackend),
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
export function loadedDocumentToBackend(document: SearchLoadedDocument) {
  return {
    story_id: document.storyId,
    document_id: document.documentId,
    title: document.title,
    content: document.content,
    target_type: document.targetType,
  };
}
