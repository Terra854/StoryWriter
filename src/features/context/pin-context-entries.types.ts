/**
 * Defines TypeScript contracts for Pin context entries. These shapes mirror backend responses,
 * project files, or shared UI state used by the context code.
 */
import type { ProjectWorkspace, WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';

/**
 * Names the Context Candidate Source contract so related code can share one typed shape.
 */
export type ContextCandidateSource = 'pinned' | 'automatic';
/**
 * Names the Context Candidate Inclusion contract so related code can share one typed shape.
 */
export type ContextCandidateInclusion = 'guaranteed' | 'selected';

/**
 * Describes the Pin Context Candidate shape used by the Pin context entries workflow.
 */
export interface PinContextCandidate {
  item_type: 'world_entry' | string;
  id: string;
  title: string;
  content: string;
  reason: string;
  priority: number;
  source: ContextCandidateSource;
  inclusion: ContextCandidateInclusion;
}

/**
 * Describes the Pinned Context Entries Result shape used by the Pin context entries workflow.
 */
export interface PinnedContextEntriesResult {
  pinned_entries: WorkspaceWorldEntry[];
  context_candidates: PinContextCandidate[];
  workspace: ProjectWorkspace;
}

/**
 * Describes the Set Context Entry Pin Result shape used by the Pin context entries workflow.
 */
export interface SetContextEntryPinResult extends PinnedContextEntriesResult {
  entry: WorkspaceWorldEntry;
}
