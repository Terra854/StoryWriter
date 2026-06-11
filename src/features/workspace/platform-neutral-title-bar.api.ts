/**
 * Wraps Tauri command calls for Platform neutral title bar. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import type { PlatformNeutralTitleBarState } from './platform-neutral-title-bar.types';

/**
 * Performs the get Platform Neutral Title Bar State operation used by the Platform neutral
 * title bar workflow.
 */
export function getPlatformNeutralTitleBarState(): PlatformNeutralTitleBarState {
  return {
    decorativeTrafficLights: 0,
    usesPlatformNeutralSpacer: true,
  };
}
