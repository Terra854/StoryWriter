/**
 * Wraps Tauri command calls for Outline navigation. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invoke } from '@tauri-apps/api/core';

import type { OutlineNavigationModel } from './outline-navigation.types';

/**
 * Describes the Outline Navigation Request shape used by the Outline navigation workflow.
 */
export interface OutlineNavigationRequest {
  documentKey?: string | null;
  documentTitle?: string | null;
  content: string;
  enabled?: boolean;
}

/**
 * Performs the outline Navigation operation used by the Outline navigation workflow.
 */
export function outlineNavigation(
  request: OutlineNavigationRequest,
): Promise<OutlineNavigationModel> {
  return invoke<OutlineNavigationModel>('outline_navigation', { request });
}
