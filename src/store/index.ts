/**
 * Implements Index behavior for the StoryWriter layer. The file keeps related helpers and
 * declarations together so the workflow has a clear owner.
 */
/**
 * Exports shared frontend state-store entry points.
 */
import { create } from 'zustand';

/**
 * Names the Canon Status contract so related code can share one typed shape.
 */
export type CanonStatus = 'canon' | 'proposed' | 'draft' | 'deprecated';

/**
 * Describes the Project shape used by the Index workflow.
 */
export interface Project {
  id: string;
  path: string;
  name: string;
  metadata: Record<string, unknown>;
}

/**
 * Describes the Settings shape used by the Index workflow.
 */
export interface Settings {
  ai_endpoint_url: string;
  active_theme: 'light' | 'dark';
  last_project_path: string | null;
}

/**
 * Describes the App State shape used by the Index workflow.
 */
interface AppState {
  project: Project | null;
  settings: Settings;
  setProject: (project: Project | null) => void;
  updateSettings: (settings: Partial<Settings>) => void;
}

/**
 * Exposes the Zustand state and actions for the Index workflow.
 */
export const useAppStore = create<AppState>((set) => ({
  project: null,
  settings: {
    ai_endpoint_url: 'http://localhost:8080',
    active_theme: 'dark',
    last_project_path: null,
  },
  setProject: (project) => set({ project }),
  updateSettings: (newSettings) =>
    set((state) => ({
      settings: { ...state.settings, ...newSettings },
    })),
}));
