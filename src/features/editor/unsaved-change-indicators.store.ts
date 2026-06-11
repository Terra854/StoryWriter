/**
 * Owns client-side state transitions for Unsaved change indicators. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  UnsavedChangeIndicator,
  UnsavedChangeIndicatorInput,
  UnsavedChangeStatus,
} from './unsaved-change-indicators.types';

/**
 * Performs the normalize Title operation used by the Unsaved change indicators workflow.
 */
function normalizeTitle(title: string): string {
  return title.trim() || 'Untitled document';
}

/**
 * Performs the build Unsaved Change Indicator operation used by the Unsaved change indicators
 * workflow.
 */
export function buildUnsavedChangeIndicator(
  input: UnsavedChangeIndicatorInput,
): UnsavedChangeIndicator {
  const hasDocument = Boolean(input.documentId?.trim());
  const title = normalizeTitle(input.title);

  if (!hasDocument) {
    return {
      status: 'clean',
      label: 'No document open',
      tabBadge: null,
      titleSuffix: '',
      canSave: false,
      ariaLabel: 'No document is open.',
    };
  }

  const status: UnsavedChangeStatus = input.saving ? 'saving' : input.dirty ? 'dirty' : 'clean';
  if (status === 'saving') {
    return {
      status,
      label: 'Saving',
      tabBadge: 'Saving',
      titleSuffix: 'Saving',
      canSave: false,
      ariaLabel: `${title} is saving.`,
    };
  }

  if (status === 'dirty') {
    return {
      status,
      label: 'Unsaved changes',
      tabBadge: 'Modified',
      titleSuffix: 'Unsaved',
      canSave: true,
      ariaLabel: `${title} has unsaved changes.`,
    };
  }

  return {
    status,
    label: 'Saved',
    tabBadge: null,
    titleSuffix: '',
    canSave: false,
    ariaLabel: `${title} is saved with ${input.wordCount.toLocaleString()} words.`,
  };
}

/**
 * Describes the Unsaved Change Indicator Store shape used by the Unsaved change indicators
 * workflow.
 */
interface UnsavedChangeIndicatorStore {
  indicator: UnsavedChangeIndicator | null;
  setIndicator: (indicator: UnsavedChangeIndicator | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Unsaved change indicators workflow.
 */
export const useUnsavedChangeIndicatorStore = create<UnsavedChangeIndicatorStore>((set) => ({
  indicator: null,
  setIndicator: (indicator) => set({ indicator }),
}));
