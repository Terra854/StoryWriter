/** Page saved world metadata locally, keeping drafts selectable and unassigned entries reachable. */
import { useMemo, useState, type ReactNode } from 'react';
import type {
  WorkspaceWorldEntry,
  WorkspaceWorldCategory,
} from '../workspace/projectWorkspace.types';
import './world-library.css';

const pageSize = 40;

/** Display a qualifying alias or ID without changing the saved entry name. */
type Row = { entry: WorkspaceWorldEntry; detail?: string };
/** Each chunk keeps the full group count. A missing owner has no create action. */
interface Group {
  category: WorkspaceWorldCategory | null;
  rows: Row[];
  total: number;
}
/** Rendering stays with the existing tree so drag, open and delete callbacks retain their owners. */
interface Props {
  entries: WorkspaceWorldEntry[];
  categories: WorkspaceWorldCategory[];
  titles: ReadonlyMap<string, string>;
  renderGroup: (group: Group, filtering: boolean) => ReactNode;
}

/** Canonical equivalents should be discoverable even if the keyboard combined the accent. */
function fold(text: string) {
  return text.normalize('NFC').toLowerCase();
}

/** Build groups in one pass over entries. Empty categories count as one row when browsing. */
function libraryGroups({ entries, categories, titles }: Omit<Props, 'renderGroup'>, query: string) {
  const needle = fold(query.trim());
  const groups: Group[] = categories.map((category) => ({ category, rows: [], total: 0 }));
  const byCategory = new Map(groups.map((group) => [group.category!.id, group]));
  const unassigned: Group = { category: null, rows: [], total: 0 };
  const names = new Map<string, number>();
  const title = (entry: WorkspaceWorldEntry) => titles.get('world-entry:' + entry.id) || entry.name;
  for (const entry of entries) {
    const name = fold(title(entry));
    names.set(name, (names.get(name) ?? 0) + 1);
  }
  for (const entry of entries) {
    const label = title(entry);
    const name = fold(label);
    let detail = '';
    if (needle && !name.includes(needle)) {
      if (fold(entry.name).includes(needle)) detail = 'Saved as ' + entry.name;
      else {
        const alias = entry.aliases?.find((value) => fold(value).includes(needle));
        if (!alias) continue;
        detail = 'Alias · ' + alias;
      }
    }
    if ((names.get(name) ?? 0) > 1) detail = [detail, entry.id].filter(Boolean).join(' · ');
    const group = byCategory.get(entry.category_id) ?? unassigned;
    group.rows.push({ entry, detail });
    group.total++;
  }
  if (unassigned.total) groups.push(unassigned);
  return needle ? groups.filter((group) => group.total > 0) : groups;
}

/** Slice group contents, including empty categories, before mounting any row controls. */
function libraryPage(groups: Group[], requested: number) {
  const count = groups.reduce((sum, group) => sum + Math.max(1, group.total), 0);
  const pages = Math.max(1, Math.ceil(count / pageSize));
  const page = Math.min(requested, pages - 1);
  let skip = page * pageSize,
    remaining = pageSize;
  const visible: Group[] = [];
  for (const group of groups) {
    if (!remaining) break;
    const size = Math.max(1, group.total);
    if (skip >= size) {
      skip -= size;
      continue;
    }
    const rows = group.rows.slice(skip, skip + remaining);
    visible.push({ ...group, rows });
    remaining -= Math.max(1, rows.length);
    skip = 0;
  }
  return { page, pages, visible };
}

/** Keep the query local to this mounted project. No prose, fact or working-copy reads are required. */
export function WorldLibrary({ entries, categories, titles, renderGroup }: Props) {
  const [query, setQuery] = useState('');
  const [requested, setRequested] = useState(0);
  const groups = useMemo(
    () => libraryGroups({ entries, categories, titles }, query),
    [entries, categories, titles, query],
  );
  const { page, pages, visible } = libraryPage(groups, requested);
  const filtering = !!query.trim();
  const hits = groups.reduce((n, group) => n + group.total, 0);
  return (
    <>
      {entries.length > 0 && (
        <div className="world-discovery">
          <input
            type="search"
            aria-label="Find a world entry by name or alias"
            placeholder="Find name or alias…"
            maxLength={256}
            value={query}
            onChange={(event) => {
              setQuery(event.currentTarget.value);
              setRequested(0);
            }}
          />
          <div role="status">
            {filtering && (
              <span>
                {hits} {hits === 1 ? 'match' : 'matches'}
              </span>
            )}
            {pages > 1 && (
              <span>
                Page {page + 1} of {pages}
              </span>
            )}
          </div>
        </div>
      )}
      {visible.map((group) => renderGroup(group, filtering))}
      {pages > 1 && (
        <div className="world-paging">
          <button type="button" disabled={page === 0} onClick={() => setRequested(page - 1)}>
            Previous entries
          </button>
          <button type="button" disabled={page + 1 >= pages} onClick={() => setRequested(page + 1)}>
            Next entries
          </button>
        </div>
      )}
    </>
  );
}
