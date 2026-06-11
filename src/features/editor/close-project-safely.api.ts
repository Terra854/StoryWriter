/**
 * Wraps Tauri command calls for Close project safely. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

/**
 * Performs the close Project Safety Status operation used by the Close project safely
 * workflow.
 */
export function closeProjectSafetyStatus(dirtyDocumentCount: number) {
  return invokeCommand('close_project_safety_status', {
    request: { dirty_document_count: dirtyDocumentCount },
  });
}
