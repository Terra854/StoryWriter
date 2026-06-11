/**
 * Implements Progress Events behavior for the shared frontend layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import type { ProgressEvent } from 'src/shared/types/commandEnvelope';

/**
 * Performs the listen For Progress operation used by the Progress Events workflow.
 */
export function listenForProgress(handler: (event: ProgressEvent) => void): Promise<UnlistenFn> {
  return listen<ProgressEvent>('storywriter://progress', (event) => handler(event.payload));
}
