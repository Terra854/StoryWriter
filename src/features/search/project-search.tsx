/**
 * Renders the Project search interface for the search feature. Components here translate props
 * and store state into author-facing controls.
 */
import * as React from 'react';
import type { SceneSuggestion } from '../editor/scene-defaults';
import { ScenePolicyFields } from './scene-policy';
import { orderedYear } from '../world/chronology';
import type { EvidenceAnchor, ScenePolicy } from './story-memory.types';

import { Icon } from '../../app/storywriter-ui/icons';
import { shortcutLabel } from '../../shared/platformShortcuts';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { workspaceEmptyState } from '../workspace/empty-states.store';

import {
  cancelProjectSearch,
  emptyProjectSearchFilters,
  loadProjectSearchFilters,
  searchProject,
} from './project-search.api';
import type {
  ProjectSearchFilters,
  ProjectSearchResult,
  ProjectSearchResponse,
  SearchContentType,
  SearchFilterOption,
  SearchLoadedDocument,
} from './project-search.types';

/**
 * Describes the Project Search Panel Props shape used by the Project search workflow.
 */
export interface SearchMemory {
  query?: string;
  filters?: ProjectSearchFilters;
  semantic?: boolean;
  page?: number;
  temporal?: ScenePolicy;
  strictScene?: boolean;
}

/** The shell owns one ephemeral snapshot for its current project session only. */
interface ProjectSearchPanelProps {
  memory?: SearchMemory;
  focusRequest?: number;
  onReturn?: () => void;
  scene?: SceneSuggestion;
  projectPath: string;
  loadedDocuments: SearchLoadedDocument[];
  onOpenResult: (result: ProjectSearchResult) => void;
  onOpenCitation?: (anchor: EvidenceAnchor) => void;
  currentStoryId?: string | null;
  viewpoints?: Array<{ id: string; name: string }>;
}

/**
 * Stores the CONTENT FILTERS value used by the Project search workflow.
 */
const CONTENT_FILTERS: Array<{ id: SearchContentType; label: string }> = [
  { id: 'manuscript', label: 'Manuscripts' },
  { id: 'world_entry', label: 'World entries' },
  { id: 'world_fact', label: 'Facts' },
  { id: 'timeline_event', label: 'Timeline' },
];

/**
 * Renders or coordinates Project Search Panel for the Project search UI flow.
 */
export function ProjectSearchPanel(props: ProjectSearchPanelProps) {
  // Never expose a previous project's terms, source names or pending results after a switch.
  return <ProjectSearchSession key={props.projectPath} {...props} />;
}

/** Keep pending requests and filters isolated to one open project. */
function ProjectSearchSession({
  memory,
  focusRequest,
  onReturn,
  projectPath,
  loadedDocuments,
  onOpenResult,
  onOpenCitation,
  currentStoryId,
  viewpoints,
  scene,
}: ProjectSearchPanelProps) {
  const input = React.useRef<globalThis.HTMLInputElement>(null);
  React.useLayoutEffect(() => {
    if (focusRequest) {
      input.current?.focus();
      input.current?.select();
    }
  }, [focusRequest]);
  const [semantic, setSemantic] = React.useState(memory?.semantic ?? false);
  const [page, setPage] = React.useState(memory?.page ?? 1);
  const [refresh, setRefresh] = React.useState(0);
  const [temporal, setTemporal] = React.useState<ScenePolicy>(
    memory?.temporal ?? { mode: 'research' },
  );
  const [strictScene, setStrictScene] = React.useState(memory?.strictScene ?? true);
  const [pendingPolicy, setPendingPolicy] = React.useState<ScenePolicy | null>(null);
  const pageSize = 20;
  const [pausedRequest, setPausedRequest] = React.useState<symbol | null>(null);
  const [query, setQuery] = React.useState(memory?.query ?? '');
  const [filters, setFilters] = React.useState<ProjectSearchFilters>(
    () => memory?.filters ?? emptyProjectSearchFilters(),
  );
  // Retain inputs only. Results and any permission to act must be verified again.
  React.useLayoutEffect(() => {
    if (memory) Object.assign(memory, { query, filters, semantic, page, temporal, strictScene });
  }, [memory, query, filters, semantic, page, temporal, strictScene]);
  const [filterOptions, setFilterOptions] = React.useState<{
    stories: SearchFilterOption[];
    categories: SearchFilterOption[];
    statuses: SearchFilterOption[];
  }>({ stories: [], categories: [], statuses: [] });
  const [filterError, setFilterError] = React.useState<string | null>(null);
  // Only render results for the exact inputs that produced them, including overlays and refresh.
  const request = React.useMemo(
    () => ({
      identity: Symbol(),
      projectPath,
      refresh,
      input: {
        query: query.trim(),
        semantic,
        filters,
        loadedDocuments,
        limit: pageSize,
        page,
        currentStoryId,
        temporal,
        strictScene,
      },
    }),
    [
      projectPath,
      refresh,
      query,
      semantic,
      filters,
      loadedDocuments,
      page,
      currentStoryId,
      temporal,
      strictScene,
    ],
  );
  const [completed, setCompleted] = React.useState<{
    request: typeof request;
    response?: ProjectSearchResponse;
    error?: string;
  }>();
  const current = completed?.request === request ? completed : null;
  const results = current?.response?.results ?? [];
  const total = current?.response?.total ?? current?.response?.resultCount ?? 0;
  const coverage = current?.response?.coverage;
  const loading = !!query.trim() && !current;
  const error = current?.error ?? filterError;

  React.useEffect(() => {
    let cancelled = false;
    void loadProjectSearchFilters(projectPath)
      .then((options) => {
        if (!cancelled) {
          setFilterError(null);
          setFilterOptions({
            stories: options.stories,
            categories: options.categories,
            statuses: options.statuses,
          });
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setFilterError(
            formatRecoverableError({
              error: err,
              fallbackMessage: 'Could not load search filters.',
              fallbackRecovery: ['Check that the project is still available, then reopen search.'],
            }),
          );
        }
      });
    return () => {
      cancelled = true;
    };
  }, [projectPath, refresh]);

  React.useEffect(() => {
    let cancelled = false;
    if (!request.input.query || pausedRequest === request.identity) return;
    let running = false;
    const requestId = window.crypto.randomUUID();
    const timer = window.setTimeout(() => {
      running = true;
      void searchProject(request.projectPath, { ...request.input, requestId })
        .then((response) => {
          if (cancelled) return;
          const count = response.total ?? response.resultCount;
          // A refreshed or edited corpus may have fewer pages.
          if (request.input.page > 1 && (request.input.page - 1) * pageSize >= count) {
            setPage(1);
            return;
          }
          setCompleted({ request, response });
        })
        .catch((err: unknown) => {
          if (!cancelled)
            setCompleted({
              request,
              error: formatRecoverableError({
                error: err,
                fallbackMessage: 'Search failed.',
                fallbackRecovery: [
                  request.input.semantic
                    ? 'Switch to Exact wording or check the local search model installation.'
                    : 'Try a shorter query or reopen the project if the folder moved.',
                ],
              }),
            });
        })
        .finally(() => {
          running = false;
        });
    }, 160);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
      if (running) void cancelProjectSearch(requestId).catch(() => {});
    };
  }, [request, pausedRequest]);

  const updateArrayFilter = (key: keyof ProjectSearchFilters, value: string, exclusive = false) => {
    prepareFilterChange();
    setFilters((current) => {
      const currentValues = current[key] as string[];
      const nextValues = currentValues.includes(value)
        ? currentValues.filter((candidate) => candidate !== value)
        : exclusive
          ? [value]
          : [...currentValues, value];
      return { ...current, [key]: nextValues };
    });
  };

  const updateContentTypeFilter = (value: SearchContentType | null) => {
    prepareFilterChange();
    setFilters((current) => {
      if (!value) return { ...current, contentTypes: [] };
      return {
        ...current,
        contentTypes: [value],
        storyIds: value === 'manuscript' ? current.storyIds : [],
        categoryIds: value === 'world_entry' || value === 'world_fact' ? current.categoryIds : [],
      };
    });
  };

  const toggleStoryFilter = (id: string) => {
    prepareFilterChange();
    setFilters((current) => {
      const selected = current.storyIds.includes(id);
      return {
        ...current,
        contentTypes: selected ? current.contentTypes : ['manuscript'],
        storyIds: selected
          ? current.storyIds.filter((candidate) => candidate !== id)
          : [...current.storyIds, id],
        categoryIds: selected ? current.categoryIds : [],
      };
    });
  };

  const toggleCategoryFilter = (id: string) => {
    prepareFilterChange();
    setFilters((current) => {
      const selected = current.categoryIds.includes(id);
      return {
        ...current,
        contentTypes:
          selected || current.contentTypes.includes('world_fact')
            ? current.contentTypes
            : ['world_entry'],
        storyIds: selected ? current.storyIds : [],
        categoryIds: selected
          ? current.categoryIds.filter((candidate) => candidate !== id)
          : [...current.categoryIds, id],
      };
    });
  };

  const updateQuery = (value: string) => {
    setPage(1);
    setQuery(value);
  };

  const activeFilterCount =
    filters.contentTypes.length +
    filters.storyIds.length +
    filters.categoryIds.length +
    filters.statuses.length;
  const emptySearch = workspaceEmptyState('search');

  const prepareFilterChange = () => {
    setPage(1);
  };

  const clearFilters = () => {
    prepareFilterChange();
    setFilters(emptyProjectSearchFilters());
  };

  return (
    <aside className="sidebar mode-aside">
      <div className="mode-panel project-search-panel">
        <div className="mode-head">
          <h3>Search</h3>
          <span className="mode-sub">local passage lookup</span>
          <button
            className="chip"
            type="button"
            onClick={() => {
              setPage(1);
              setRefresh((value) => value + 1);
            }}
          >
            Refresh search
          </button>
        </div>

        <div className="search-bar">
          <Icon name="search" size={13} />
          <input
            ref={input}
            onKeyDown={(event) => {
              if (event.key === 'Escape' && !event.nativeEvent.isComposing && onReturn) {
                event.preventDefault();
                onReturn();
              }
            }}
            aria-label="Search project"
            value={query}
            onChange={(event) => updateQuery(event.target.value)}
            placeholder="Search project..."
          />
          <span className="hint">{shortcutLabel('findProject')}</span>
        </div>

        <div className="filter-row search-filter-row" role="group" aria-label="Search mode">
          {[
            { label: 'Exact wording', enabled: false },
            { label: 'Similar meaning', enabled: true },
          ].map(({ label, enabled }) => (
            <button
              key={label}
              type="button"
              className={'chip' + (semantic === enabled ? ' on' : '')}
              aria-pressed={semantic === enabled}
              onClick={() => {
                setPage(1);
                setSemantic(enabled);
              }}
            >
              {label}
            </button>
          ))}
        </div>
        {semantic && <p>Ranked locally by meaning. Check the quoted passages for relevance.</p>}

        <div className="filter-row search-filter-row">
          <button
            type="button"
            className={'chip' + (filters.contentTypes.length === 0 ? ' on' : '')}
            onClick={() => updateContentTypeFilter(null)}
          >
            Everything
          </button>
          {CONTENT_FILTERS.map((option) => (
            <button
              key={option.id}
              type="button"
              className={'chip' + (filters.contentTypes.includes(option.id) ? ' on' : '')}
              onClick={() => updateContentTypeFilter(option.id)}
            >
              {option.label}
            </button>
          ))}
          {activeFilterCount > 0 && (
            <button type="button" className="chip ghost" onClick={clearFilters}>
              Clear
            </button>
          )}
        </div>

        {scene?.policy && (
          <button
            type="button"
            className="btn-ghost"
            onClick={() => {
              setPage(1);
              setTemporal(scene.policy!);
              setPendingPolicy(null);
            }}
          >
            Use {scene.label} · year {orderedYear(scene.policy.cutoff, scene.policy.cutoff_order)}
          </button>
        )}
        {scene?.mixed && (
          <p>Different or unknown dates or viewpoints. A single cutoff applies to all results.</p>
        )}
        <ScenePolicyFields
          value={pendingPolicy ?? temporal}
          dirty={!!pendingPolicy}
          viewpoints={viewpoints}
          onChange={setPendingPolicy}
          onApply={() => {
            if (pendingPolicy) {
              setPage(1);
              setTemporal(pendingPolicy);
              setPendingPolicy(null);
            }
          }}
        />
        {temporal.mode === 'scene' && (
          <div className="scene-policy-notice">
            <label className="checkbox-row">
              <input
                type="checkbox"
                disabled={!!pendingPolicy}
                checked={strictScene}
                onChange={(event) => {
                  setPage(1);
                  setStrictScene(event.target.checked);
                }}
              />
              Strict scene filtering
            </label>
            <p>
              {strictScene
                ? 'Notes and unsaved prose are withheld. Supporting passages need a verified date by the cutoff and the chosen viewpoint.'
                : 'Prose and notes may reveal later events or details the viewpoint character has yet to learn.'}
            </p>
          </div>
        )}
        <FilterGroup
          label="Stories"
          values={filterOptions.stories}
          selected={filters.storyIds}
          onToggle={toggleStoryFilter}
        />
        <FilterGroup
          label="World"
          values={filterOptions.categories}
          selected={filters.categoryIds}
          onToggle={toggleCategoryFilter}
        />
        <FilterGroup
          label="Status"
          values={filterOptions.statuses}
          selected={filters.statuses}
          onToggle={(id) => updateArrayFilter('statuses', id)}
        />

        <div className="results">
          <div className="results-head" role="status" aria-live="polite">
            {pausedRequest === request.identity
              ? 'Search stopped.'
              : loading
                ? 'Searching...'
                : query.trim()
                  ? results.length + ' of ' + total + ' matches · Page ' + page
                  : 'Type to search'}
          </div>

          {loading &&
            (pausedRequest === request.identity ? (
              <button className="btn" onClick={() => setPausedRequest(null)}>
                Resume search
              </button>
            ) : (
              <div className="search-message">
                Checking permitted files…{' '}
                <button className="btn" onClick={() => setPausedRequest(request.identity)}>
                  Stop search
                </button>
              </div>
            ))}
          {error && (
            <div className="search-message error" role="alert">
              {error}
            </div>
          )}
          {pendingPolicy && (
            <div className="search-message" role="status">
              Apply the new evidence mode to update results.
            </div>
          )}
          {coverage && (
            <div className="search-message">
              <span>{coverage.searched} sources searched</span>
              {!!coverage.failed.length && (
                <div role="status">
                  Incomplete search. Could not read {coverage.failed.join(', ')}.
                </div>
              )}
            </div>
          )}
          {total > pageSize && (
            <div className="filter-row search-filter-row">
              <button
                type="button"
                className="chip"
                disabled={page <= 1}
                onClick={() => setPage(page - 1)}
              >
                Previous page
              </button>
              <button
                type="button"
                className="chip"
                disabled={page * pageSize >= total}
                onClick={() => setPage(page + 1)}
              >
                Next page
              </button>
            </div>
          )}
          {!error &&
            !loading &&
            !query.trim() &&
            filterOptions.stories.length === 0 &&
            filterOptions.categories.length === 0 && (
              <div className="search-message">
                <strong>{emptySearch.title}</strong>
                <span>{emptySearch.message}</span>
              </div>
            )}
          {!error && !loading && query.trim() && results.length === 0 && (
            <div className="search-message">
              {coverage?.failed.length
                ? 'No matches in readable sources.'
                : 'No matching passages.'}
            </div>
          )}

          {results.map((result) => (
            <button
              key={result.id}
              type="button"
              className="result search-result"
              disabled={!!pendingPolicy || (!!result.anchor && !onOpenCitation)}
              onClick={() =>
                result.anchor ? onOpenCitation?.(result.anchor) : onOpenResult(result)
              }
            >
              <div className="result-head search-result-head">
                <span className={'result-kind kind-' + result.targetType}>
                  <Icon name={result.targetType === 'manuscript' ? 'doc' : 'scroll'} size={10} />
                  {
                    {
                      manuscript: 'Manuscript',
                      world_entry: 'World',
                      world_fact: 'Fact',
                      timeline_event: 'Event',
                    }[result.targetType]
                  }
                </span>
                <span className="search-result-title">{result.title}</span>
              </div>
              <div className="search-result-meta">
                <span>{result.sourceLabel}</span>
                {result.anchor && (
                  <span title="Character range">
                    {result.anchor.start}–{result.anchor.end}
                  </span>
                )}
                {result.line && <span>Ln {result.line}</span>}
                <span>{Math.round(result.score)}</span>
              </div>
              <div className="result-snippet">
                {highlightSnippet(result.snippet, result.anchor?.quote ?? query, result.anchor)}
              </div>
              <div className="result-note">
                {result.reason || result.status || 'available'}
                {result.isOpenEditorVersion ? ' · open editor version' : ''}
              </div>
            </button>
          ))}
        </div>
      </div>
    </aside>
  );
}

/**
 * Renders or coordinates Filter Group for the Project search UI flow.
 */
function FilterGroup({
  label,
  values,
  selected,
  onToggle,
}: {
  label: string;
  values: SearchFilterOption[];
  selected: string[];
  onToggle: (id: string) => void;
}) {
  if (values.length === 0) return null;

  return (
    <div className="filter-row search-filter-row">
      <span className="filter-label">{label}</span>
      {values.map((option) => (
        <button
          key={option.id}
          type="button"
          className={'chip' + (selected.includes(option.id) ? ' on' : '')}
          onClick={() => onToggle(option.id)}
        >
          {option.label}
          <span className="search-filter-count">{option.count}</span>
        </button>
      ))}
    </div>
  );
}

/**
 * Renders or coordinates highlight Snippet for the Project search UI flow.
 */
function highlightSnippet(snippet: string, query: string, anchor?: EvidenceAnchor) {
  // A passage can contain the term several times. Its verified neighbors identify the selected hit.
  if (anchor && snippet.indexOf(anchor.quote) !== snippet.lastIndexOf(anchor.quote)) {
    return (
      <>
        {anchor.before}
        <mark>{anchor.quote}</mark>
        {anchor.after}
      </>
    );
  }
  // Slice the original string. Lowercasing a full copy can shift indices after characters such as İ.
  if (!query) return snippet;
  const index = snippet.indexOf(query);
  if (index < 0) return snippet;

  return (
    <>
      {snippet.slice(0, index)}
      <mark>{snippet.slice(index, index + query.length)}</mark>
      {snippet.slice(index + query.length)}
    </>
  );
}
