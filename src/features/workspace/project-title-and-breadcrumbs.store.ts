/**
 * Owns client-side state transitions for Project title and breadcrumbs. Views use this store
 * so loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type { ProjectTitleBreadcrumbs } from './project-title-and-breadcrumbs.types';

/**
 * Describes the Project Title Breadcrumbs Store shape used by the Project title and
 * breadcrumbs workflow.
 */
interface ProjectTitleBreadcrumbsStore {
  breadcrumbs: ProjectTitleBreadcrumbs | null;
  setBreadcrumbs: (breadcrumbs: ProjectTitleBreadcrumbs | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Project title and breadcrumbs workflow.
 */
export const useProjectTitleBreadcrumbsStore = create<ProjectTitleBreadcrumbsStore>((set) => ({
  breadcrumbs: null,
  setBreadcrumbs: (breadcrumbs) => set({ breadcrumbs }),
}));
