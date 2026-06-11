/**
 * Owns client-side state transitions for Create a project. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

/**
 * Describes the Create Project Store shape used by the Create a project workflow.
 */
interface CreateProjectStore {
  dialogOpen: boolean;
  draftName: string;
  openDialog: () => void;
  closeDialog: () => void;
  setDraftName: (draftName: string) => void;
}

/**
 * Exposes the Zustand state and actions for the Create a project workflow.
 */
export const useCreateProjectStore = create<CreateProjectStore>((set) => ({
  dialogOpen: false,
  draftName: '',
  openDialog: () => set({ dialogOpen: true, draftName: '' }),
  closeDialog: () => set({ dialogOpen: false }),
  setDraftName: (draftName) => set({ draftName }),
}));
