/**
 * Defines TypeScript contracts for Inline entity links. These shapes mirror backend responses,
 * project files, or shared UI state used by the context code.
 */
import type { ProjectWorkspace, WorkspaceEntityLink } from '../workspace/projectWorkspace.types';

/**
 * Names the Inline Entity Link contract so related code can share one typed shape.
 */
export type InlineEntityLink = WorkspaceEntityLink;

/** Bind each write to the same canonical folder and project UUID as the open workspace. */
export type LinkReviewOwner = { project_id: string; resolved_root: string };

/**
 * Describes the Entity Links Result shape used by the Inline entity links workflow.
 */
export interface EntityLinksResult {
  links: InlineEntityLink[];
  workspace: ProjectWorkspace;
}

/**
 * Describes the Inline Entity Link Draft shape used by the Inline entity links workflow.
 */
export interface InlineEntityLinkDraft {
  storyId: string;
  documentId: string;
  entryId: string;
  rangeStart: number;
  rangeEnd: number;
  text?: string | null;
}

/**
 * Describes the Inline Entity Link Interaction shape used by the Inline entity links workflow.
 */
export interface InlineEntityLinkInteraction {
  entryId: string;
  text: string;
  rect: DOMRect;
}

/** Guarded editor writes include the selected quote and version captured when choosing. */
export interface EntityLinkChoice extends InlineEntityLinkDraft {
  owner: LinkReviewOwner;
  text: string;
  expectedDiskVersion: string;
  replaceLinkId?: string;
}

/** Apply this metadata to the matching open tab without replacing any newer draft text. */
export interface BoundEntityLinks {
  links: InlineEntityLink[];
  workspace: Pick<ProjectWorkspace, 'root_path' | 'project_id'>;
  story_id: string;
  document_id: string;
  disk_version: string;
}
