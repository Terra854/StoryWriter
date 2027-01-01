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

/** Order reads and mutations together, including the refresh after a project transition. */
export const useStartFromHomeStore = create<StartFromHomeStore>((set, get) => {
  let latest = 0;
  let replacement = 0;
  let pendingRemoval: Promise<void> | undefined;

  /** Only the latest request can finish loading or report a failure. */
  function begin() {
    const request = ++latest;
    set({ loading: true, error: null });
    return request;
  }

  return {
    recentProjects: [],
    loading: false,
    error: null,
    setRecentProjects: (recentProjects) => {
      replacement = ++latest;
      set({ recentProjects, loading: false, error: null });
    },
    loadRecentProjects: async () => {
      const request = begin();
      // Listing snapshots the file before probing paths. Never take a snapshot mid-removal.
      if (pendingRemoval) await pendingRemoval;
      if (request !== latest) return;
      try {
        const recentProjects = await listRecentProjects();
        if (request === latest) set({ recentProjects, loading: false, error: null });
      } catch (error) {
        if (request === latest) set({ error: String(error), loading: false });
      }
    },
    removeRecentProjectEntry: async (rootPath) => {
      const request = begin();
      const prior = pendingRemoval;
      // Native mutations return complete snapshots. Dispatch them in author order, even
      // when the preceding request failed. A committed replacement invalidates older work.
      const remove = async () => {
        if (prior) await prior;
        if (request < replacement) return get().recentProjects;
        try {
          const recentProjects = await removeRecentProject(rootPath);
          if (request < replacement) return get().recentProjects;
          // A queued read or removal still needs the last committed list if it fails.
          set({ recentProjects, loading: request !== latest, error: null });
          return recentProjects;
        } catch (error) {
          // App surfaces rejected removals as launch errors, even outside the Home view.
          if (request !== latest) return get().recentProjects;
          set({ error: String(error), loading: false });
          throw error;
        }
      };
      const result = remove();
      const settled = result.then(
        () => undefined,
        () => undefined,
      );
      pendingRemoval = settled;
      try {
        return await result;
      } finally {
        if (pendingRemoval === settled) pendingRemoval = undefined;
      }
    },
  };
});
