/**
 * Wraps Tauri command calls for Entity peek cards. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { EntityPeekCardResult } from './entity-peek-cards.types';

/**
 * Performs the read Entity Peek Card operation used by the Entity peek cards workflow.
 */
export function readEntityPeekCard(
  projectPath: string,
  entryId: string,
  viewYear?: number | null,
): Promise<EntityPeekCardResult> {
  return invokeCommand<EntityPeekCardResult>('read_entity_peek_card', {
    request: {
      project_path: projectPath,
      entry_id: entryId,
      view_year: viewYear ?? null,
    },
  });
}
