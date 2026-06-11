/**
 * Wraps Tauri command calls for Unsaved change indicators. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invoke } from '@tauri-apps/api/core';

import type {
  UnsavedChangeIndicator,
  UnsavedChangeIndicatorInput,
} from './unsaved-change-indicators.types';

/**
 * Describes the Unsaved Change Indicator Response shape used by the Unsaved change indicators
 * workflow.
 */
interface UnsavedChangeIndicatorResponse {
  status: UnsavedChangeIndicator['status'];
  label: string;
  tab_badge: string | null;
  title_suffix: string;
  can_save: boolean;
  aria_label: string;
}

/** Calls the backend command that performs the get unsaved change indicator workflow. */
export async function getUnsavedChangeIndicator(
  input: UnsavedChangeIndicatorInput,
): Promise<UnsavedChangeIndicator> {
  const response = await invoke<UnsavedChangeIndicatorResponse>('unsaved_change_indicator_status', {
    request: {
      document_id: input.documentId,
      title: input.title,
      dirty: input.dirty,
      saving: input.saving,
      word_count: input.wordCount,
    },
  });

  return {
    status: response.status,
    label: response.label,
    tabBadge: response.tab_badge,
    titleSuffix: response.title_suffix,
    canSave: response.can_save,
    ariaLabel: response.aria_label,
  };
}
