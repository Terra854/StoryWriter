/**
 * Owns client-side state transitions for Start from home. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import { listRecentProjects, removeRecentProject } from './start-from-home.api';
import type { StartFromHomeRecentProject, StartFromHomeState } from './start-from-home.types';

/**
 * Describes the Start From Home Store shape used by the Start from home workflow.
 */
interface StartFromHomeStore extends StartFromHomeState {
  setRecentProjects: (recentProjects: StartFromHomeRecentProject[]) => void;
  loadRecentProjects: () => Promise<void>;
  removeRecentProjectEntry: (rootPath: string) => Promise<StartFromHomeRecentProject[]>;
}

/**
 * Exposes the Zustand state and actions for the Start from home workflow.
 */
export const useStartFromHomeStore = create<StartFromHomeStore>((set) => ({
  recentProjects: [],
  loading: false,
  error: null,
  setRecentProjects: (recentProjects) => set({ recentProjects, error: null }),
  loadRecentProjects: async () => {
    set({ loading: true, error: null });
    try {
      const recentProjects = await listRecentProjects();
      set({ recentProjects, loading: false });
    } catch (error) {
      set({ error: String(error), loading: false });
    }
  },
  removeRecentProjectEntry: async (rootPath) => {
    set({ loading: true, error: null });
    try {
      const recentProjects = await removeRecentProject(rootPath);
      set({ recentProjects, loading: false });
      return recentProjects;
    } catch (error) {
      set({ error: String(error), loading: false });
      throw error;
    }
  },
}));
