/**
 * Defines shared frontend state for Document Tab Store. Centralizing this state prevents
 * feature views from duplicating cross-workspace coordination.
 */
import { create } from 'zustand';

/**
 * Describes the Document Tab State shape used by the Document Tab Store workflow.
 */
export interface DocumentTabState {
  id: string;
  targetId: string;
  title: string;
  dirty: boolean;
}

/**
 * Describes the Document Tab Store shape used by the Document Tab Store workflow.
 */
interface DocumentTabStore {
  activeTabId: string | null;
  tabs: DocumentTabState[];
  setTabs: (tabs: DocumentTabState[]) => void;
  setActiveTabId: (id: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Document Tab Store workflow.
 */
export const useDocumentTabStore = create<DocumentTabStore>((set) => ({
  activeTabId: null,
  tabs: [],
  setTabs: (tabs) => set({ tabs }),
  setActiveTabId: (activeTabId) => set({ activeTabId }),
}));
