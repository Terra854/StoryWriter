/** Keep an author's wide-screen panel choices separate from temporary compact and focus layouts. */
import { useEffect, useLayoutEffect, useState } from 'react';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import {
  reconcileResponsiveWorkspacePanels,
  responsivePanelModeFromWindow,
} from './responsive-workspace-panels.store';
import type { ResponsiveWorkspacePanelsState } from './responsive-workspace-panels.types';

/** The only durable choices. No tab contents, selections, or transient focus state are persisted. */
type Panels = Pick<
  ResponsiveWorkspacePanelsState,
  'sidebarVisible' | 'contextVisible' | 'contextRevealMode'
> & {
  rightPanelMode: 'context' | 'assistant';
};
type Owner = Pick<ProjectWorkspace, 'project_id' | 'root_path' | 'resolved_root'>;
type Layout = { key: string | null; wide: Panels; narrow: Panels | null; changed: boolean };
const defaults: Panels = {
  sidebarVisible: true,
  contextVisible: true,
  contextRevealMode: false,
  rightPanelMode: 'context',
};
const storageKey = 'storywriter.workspacePanels.v1';
const maxRows = 12;
const maxBytes = 65536;

/** Distinguish copied projects and repointed folders even if the visible path or project ID matches. */
function panelKey(owner?: Owner | null) {
  if (!owner) return null;
  const parts = [owner.project_id, owner.root_path, owner.resolved_root];
  if (!parts.every((part) => typeof part === 'string' && part.trim() && part.length <= 2048))
    return null;
  const key = JSON.stringify(parts);
  return key.length <= 4096 ? key : null;
}

/** Validate all fields before reusing saved settings or carrying them through a subsequent write. */
function validRow(row: unknown): row is [string, Panels] {
  if (!Array.isArray(row) || row.length !== 2) return false;
  const [key, p] = row;
  if (
    typeof key !== 'string' ||
    key.length > 4096 ||
    !p ||
    typeof p !== 'object' ||
    Object.keys(p).length !== 4
  )
    return false;
  try {
    const [project_id, root_path, resolved_root] = JSON.parse(key);
    if (panelKey({ project_id, root_path, resolved_root }) !== key) return false;
  } catch {
    return false;
  }
  return (
    typeof p.sidebarVisible === 'boolean' &&
    typeof p.contextVisible === 'boolean' &&
    typeof p.contextRevealMode === 'boolean' &&
    (!p.contextRevealMode || p.contextVisible) &&
    (p.rightPanelMode === 'assistant' || p.rightPanelMode === 'context')
  );
}

/** Ignore unavailable, oversized, or malformed local settings without blocking the editor. */
function savedPanels(): [string, Panels][] {
  try {
    const raw = localStorage.getItem(storageKey);
    if (!raw || raw.length > maxBytes) return [];
    const rows: unknown = JSON.parse(raw);
    return Array.isArray(rows) && rows.length <= maxRows ? rows.filter(validRow) : [];
  } catch {
    return [];
  }
}

/** Resolve a new owner synchronously so the previous project's panels never flash on screen. */
function initialLayout(key: string | null): Layout {
  return {
    key,
    wide: key ? (savedPanels().find(([k]) => k === key)?.[1] ?? defaults) : defaults,
    narrow: null,
    changed: false,
  };
}

/** Expose the effective viewport layout and setters for deliberate workspace actions only. */
export function useWorkspacePanels(
  owner: Owner | null | undefined,
  projectOpen: boolean,
  focusMode: boolean,
) {
  const key = panelKey(owner);
  const [layout, setLayout] = useState(() => initialLayout(key));
  const [mode, setMode] = useState(() => responsivePanelModeFromWindow());
  if (layout.key !== key) setLayout(initialLayout(key));
  useLayoutEffect(() => {
    const fit = () => {
      const next = responsivePanelModeFromWindow();
      setMode(next);
      if (next === 'wide') setLayout((old) => (old.narrow ? { ...old, narrow: null } : old));
    };
    window.addEventListener('resize', fit);
    return () => window.removeEventListener('resize', fit);
  }, []);
  useEffect(() => {
    if (!key || layout.key !== key || !layout.changed) return;
    try {
      const rows = [[key, layout.wide], ...savedPanels().filter(([id]) => id !== key)].slice(
        0,
        maxRows,
      );
      while (JSON.stringify(rows).length > maxBytes) rows.pop();
      localStorage.setItem(storageKey, JSON.stringify(rows));
    } catch {
      /* Private browsing and quota errors only affect restoration. */
    }
  }, [key, layout.key, layout.wide, layout.changed]);

  const intent = mode === 'wide' ? layout.wide : (layout.narrow ?? layout.wide);
  const visible = reconcileResponsiveWorkspacePanels({ ...intent, mode, projectOpen, focusMode });
  /** Compact toggles affect only the currently displayed panel. Focus merely hides the projection. */
  const update = (patch: Partial<Panels>) =>
    setLayout((old) => {
      if (old.key !== key) return old;
      if (mode === 'wide')
        return { ...old, wide: { ...old.wide, ...patch }, narrow: null, changed: true };
      const prior = old.narrow ?? old.wide;
      const fitted = reconcileResponsiveWorkspacePanels({
        ...prior,
        mode,
        projectOpen,
        focusMode: false,
      });
      const narrow = {
        sidebarVisible: fitted.sidebarVisible,
        contextVisible: fitted.contextVisible,
        contextRevealMode: fitted.contextRevealMode,
        rightPanelMode: prior.rightPanelMode,
        ...patch,
      };
      if (patch.sidebarVisible) {
        narrow.contextVisible = false;
        narrow.contextRevealMode = false;
      }
      return { ...old, narrow };
    });
  return {
    ...visible,
    responsivePanelMode: mode,
    rightPanelMode: intent.rightPanelMode,
    intent,
    setSidebarVisible: (sidebarVisible: boolean) => update({ sidebarVisible }),
    setContextVisible: (contextVisible: boolean) =>
      update(contextVisible ? { contextVisible } : { contextVisible, contextRevealMode: false }),
    setContextRevealMode: (contextRevealMode: boolean) => update({ contextRevealMode }),
    setRightPanelMode: (rightPanelMode: Panels['rightPanelMode']) => update({ rightPanelMode }),
    applyResponsivePanelState: ({
      sidebarVisible,
      contextVisible,
      contextRevealMode,
    }: ResponsiveWorkspacePanelsState) =>
      update({ sidebarVisible, contextVisible, contextRevealMode }),
    resetPanelIntent: () => setLayout({ key, wide: defaults, narrow: null, changed: true }),
  };
}
