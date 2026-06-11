/**
 * Defines TypeScript contracts for Inline entity links. These shapes mirror backend responses,
 * project files, or shared UI state used by the context code.
 */
import type { ProjectWorkspace, WorkspaceEntityLink } from '../workspace/projectWorkspace.types';

/**
 * Names the Inline Entity Link contract so related code can share one typed shape.
 */
export type InlineEntityLink = WorkspaceEntityLink;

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
