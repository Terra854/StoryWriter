/** Persist only a safe sidebar destination. Queries and evidence never go into local storage. */
import { useEffect, useState } from 'react';
import type { ProjectWorkspace } from './projectWorkspace.types';

const storageKey = 'storywriter.activities.v1';
const allowed = new Set([
  'files',
  'timeline',
  'history',
  'search',
  'editorial',
  'continuity',
  'craft',
]);

/** Ignore corrupt preferences without changing the project's ability to open. */
function readActivities(): [string, string][] {
  try {
    const entries: unknown = JSON.parse(localStorage.getItem(storageKey) ?? '[]');
    if (!Array.isArray(entries)) return [];
    return entries
      .filter(
        (item): item is [string, string] =>
          Array.isArray(item) &&
          item.length === 2 &&
          typeof item[0] === 'string' &&
          allowed.has(item[1]),
      )
      .slice(-24);
  } catch {
    return [];
  }
}

/** The workspace component is keyed to a single project generation, including a reopen. */
export function useActivity(workspace?: ProjectWorkspace | null) {
  const key = workspace?.resolved_root
    ? JSON.stringify([workspace.project_id, workspace.root_path, workspace.resolved_root])
    : null;
  const [activity, setActivity] = useState(() =>
    key ? (readActivities().find(([id]) => id === key)?.[1] ?? 'files') : 'files',
  );
  useEffect(() => {
    if (!key || !allowed.has(activity)) return;
    const records = readActivities().filter(([id]) => id !== key);
    try {
      localStorage.setItem(storageKey, JSON.stringify([...records, [key, activity]].slice(-24)));
    } catch {
      /* Preferences are optional on restricted desktops. */
    }
  }, [activity, key]);
  return [activity, setActivity] as const;
}
