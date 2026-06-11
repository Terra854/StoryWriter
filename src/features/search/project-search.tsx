/**
 * Renders the Project search interface for the search feature. Components here translate props
 * and store state into author-facing controls.
 */
import * as React from 'react';

import { Icon } from '../../app/storywriter-ui/icons';
import { shortcutLabel } from '../../shared/platformShortcuts';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { workspaceEmptyState } from '../workspace/empty-states.store';

import {
  emptyProjectSearchFilters,
  loadProjectSearchFilters,
  searchProject,
} from './project-search.api';
import type {
  ProjectSearchFilters,
  ProjectSearchResult,
  SearchContentType,
  SearchFilterOption,
  SearchLoadedDocument,
} from './project-search.types';

/**
 * Describes the Project Search Panel Props shape used by the Project search workflow.
 */
interface ProjectSearchPanelProps {
  projectPath: string;
  loadedDocuments: SearchLoadedDocument[];
  onOpenResult: (result: ProjectSearchResult) => void;
}

/**
 * Stores the CONTENT FILTERS value used by the Project search workflow.
 */
const CONTENT_FILTERS: Array<{ id: SearchContentType; label: string }> = [
  { id: 'manuscript', label: 'Manuscripts' },
  { id: 'world_entry', label: 'World entries' },
];

/**
 * Renders or coordinates Project Search Panel for the Project search UI flow.
 */
export function ProjectSearchPanel({
  projectPath,
  loadedDocuments,
  onOpenResult,
}: ProjectSearchPanelProps) {
  const [query, setQuery] = React.useState('');
  const [filters, setFilters] = React.useState<ProjectSearchFilters>(() =>
    emptyProjectSearchFilters(),
  );
  const [filterOptions, setFilterOptions] = React.useState<{
    stories: SearchFilterOption[];
    categories: SearchFilterOption[];
    statuses: SearchFilterOption[];
  }>({ stories: [], categories: [], statuses: [] });
  const [results, setResults] = React.useState<ProjectSearchResult[]>([]);
  const [loading, setLoading] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const searchRequestId = React.useRef(0);

  React.useEffect(() => {
    let cancelled = false;
    void loadProjectSearchFilters(projectPath)
      .then((options) => {
        if (!cancelled) {
          setFilterOptions({
            stories: options.stories,
            categories: options.categories,
            statuses: options.statuses,
          });
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setError(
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
  }, [projectPath]);

  React.useEffect(() => {
    let cancelled = false;
    const requestId = searchRequestId.current + 1;
    searchRequestId.current = requestId;
    const trimmedQuery = query.trim();
    if (!trimmedQuery) {
      return () => {
        cancelled = true;
      };
    }

    const timer = window.setTimeout(() => {
      if (!cancelled) {
        setLoading(true);
        setError(null);
      }
      void searchProject(projectPath, {
        query: trimmedQuery,
        filters,
        loadedDocuments,
        limit: 80,
      })
        .then((response) => {
          if (!cancelled && searchRequestId.current === requestId) {
            setResults(response.results);
            setError(null);
          }
        })
        .catch((err: unknown) => {
          if (!cancelled && searchRequestId.current === requestId) {
            setResults([]);
            setError(
              formatRecoverableError({
                error: err,
                fallbackMessage: 'Search failed.',
                fallbackRecovery: [
                  'Try a shorter query or reopen the project if the folder moved.',
                ],
              }),
            );
          }
        })
        .finally(() => {
          if (!cancelled && searchRequestId.current === requestId) setLoading(false);
        });
    }, 160);

    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [filters, loadedDocuments, projectPath, query]);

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
        storyIds: value === 'world_entry' ? [] : current.storyIds,
        categoryIds: value === 'manuscript' ? [] : current.categoryIds,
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
        contentTypes: selected ? current.contentTypes : ['world_entry'],
        storyIds: selected ? current.storyIds : [],
        categoryIds: selected
          ? current.categoryIds.filter((candidate) => candidate !== id)
          : [...current.categoryIds, id],
      };
    });
  };

  const updateQuery = (value: string) => {
    setQuery(value);
    if (!value.trim()) {
      setResults([]);
      setLoading(false);
      setError(null);
    }
  };

  const activeFilterCount =
    filters.contentTypes.length +
    filters.storyIds.length +
    filters.categoryIds.length +
    filters.statuses.length;
  const emptySearch = workspaceEmptyState('search');

  const prepareFilterChange = () => {
    if (query.trim()) {
      setResults([]);
      setLoading(true);
      setError(null);
    }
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
          <span className="mode-sub">manuscripts and world entries</span>
        </div>

        <div className="search-bar">
          <Icon name="search" size={13} />
          <input
            aria-label="Search project"
            value={query}
            onChange={(event) => updateQuery(event.target.value)}
            placeholder="Search project..."
          />
          <span className="hint">{shortcutLabel('findProject')}</span>
        </div>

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
          <div className="results-head">
            {loading
              ? 'Searching...'
              : query.trim()
                ? `${results.length} result${results.length === 1 ? '' : 's'}`
                : 'Type to search'}
          </div>

          {error && <div className="search-message error">{error}</div>}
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
            <div className="search-message">No matching manuscripts or world entries.</div>
          )}

          {results.map((result) => (
            <button
              key={result.id}
              type="button"
              className="result search-result"
              onClick={() => onOpenResult(result)}
            >
              <div className="result-head search-result-head">
                <span className={'result-kind kind-' + result.targetType}>
                  <Icon name={result.targetType === 'manuscript' ? 'doc' : 'scroll'} size={10} />
                  {result.targetType === 'manuscript' ? 'Manuscript' : 'World'}
                </span>
                <span className="search-result-title">{result.title}</span>
              </div>
              <div className="search-result-meta">
                <span>{result.sourceLabel}</span>
                {result.line && <span>Ln {result.line}</span>}
                <span>{Math.round(result.score)}</span>
              </div>
              <div className="result-snippet">{highlightSnippet(result.snippet, query)}</div>
              <div className="result-note">
                {result.status ? result.status : 'available'}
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
      {values.slice(0, 8).map((option) => (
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
function highlightSnippet(snippet: string, query: string) {
  const normalizedQuery = query.trim().toLowerCase();
  if (!normalizedQuery) return snippet;

  const normalizedSnippet = snippet.toLowerCase();
  const index = normalizedSnippet.indexOf(normalizedQuery);
  if (index < 0) return snippet;

  return (
    <>
      {snippet.slice(0, index)}
      <mark>{snippet.slice(index, index + normalizedQuery.length)}</mark>
      {snippet.slice(index + normalizedQuery.length)}
    </>
  );
}
