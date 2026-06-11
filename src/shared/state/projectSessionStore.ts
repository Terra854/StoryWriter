/**
 * Defines shared frontend state for Project Session Store. Centralizing this state prevents
 * feature views from duplicating cross-workspace coordination.
 */
import { create } from 'zustand';

import type { ProjectIdentity, RecentProject } from 'src/shared/types/project';

/**
 * Describes the Project Session Store shape used by the Project Session Store workflow.
 */
interface ProjectSessionStore {
  activeProject: ProjectIdentity | null;
  recentProjects: RecentProject[];
  setActiveProject: (project: ProjectIdentity | null) => void;
  setRecentProjects: (projects: RecentProject[]) => void;
}

/**
 * Exposes the Zustand state and actions for the Project Session Store workflow.
 */
export const useProjectSessionStore = create<ProjectSessionStore>((set) => ({
  activeProject: null,
  recentProjects: [],
  setActiveProject: (activeProject) => set({ activeProject }),
  setRecentProjects: (recentProjects) => set({ recentProjects }),
}));
