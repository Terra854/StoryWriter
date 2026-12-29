/**
 * Wraps Tauri command calls for Inline entity links. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  BoundEntityLinks,
  EntityLinkChoice,
  EntityLinksResult,
  InlineEntityLinkDraft,
  LinkReviewOwner,
} from './inline-entity-links.types';

/**
 * Performs the list Entity Links operation used by the Inline entity links workflow.
 */
export function listEntityLinks(
  projectPath: string,
  storyId: string,
  documentId: string,
): Promise<EntityLinksResult> {
  return invokeCommand<EntityLinksResult>('list_entity_links', {
    request: {
      project_path: projectPath,
      story_id: storyId,
      document_id: documentId,
    },
  });
}

/**
 * Performs the create Entity Link operation used by the Inline entity links workflow.
 */
export function createEntityLink(
  projectPath: string,
  draft: InlineEntityLinkDraft,
  owner: LinkReviewOwner,
): Promise<BoundEntityLinks> {
  return invokeCommand<BoundEntityLinks>('create_entity_link', {
    owner,
    request: {
      project_path: projectPath,
      story_id: draft.storyId,
      document_id: draft.documentId,
      entry_id: draft.entryId,
      range_start: draft.rangeStart,
      range_end: draft.rangeEnd,
      text: draft.text ?? null,
    },
  });
}

/**
 * Performs the remove Entity Link operation used by the Inline entity links workflow.
 */
export function removeEntityLink(
  projectPath: string,
  storyId: string,
  documentId: string,
  linkId: string,
  owner: LinkReviewOwner,
): Promise<BoundEntityLinks> {
  return invokeCommand<BoundEntityLinks>('remove_entity_link', {
    owner,
    request: {
      project_path: projectPath,
      story_id: storyId,
      document_id: documentId,
      link_id: linkId,
    },
  });
}

/** Persist an explicit author choice against the exact version that supplied the selection. */
export function bindEntityLink(
  projectPath: string,
  draft: EntityLinkChoice,
): Promise<BoundEntityLinks> {
  return invokeCommand<BoundEntityLinks>('bind_entity_link', {
    owner: draft.owner,
    request: {
      project_path: projectPath,
      story_id: draft.storyId,
      document_id: draft.documentId,
      entry_id: draft.entryId,
      range_start: draft.rangeStart,
      range_end: draft.rangeEnd,
      text: draft.text,
      expected_disk_version: draft.expectedDiskVersion,
      replace_link_id: draft.replaceLinkId ?? null,
    },
  });
}
