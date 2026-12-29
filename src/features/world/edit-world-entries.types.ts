/**
 * Defines TypeScript contracts for Edit world entries. These shapes mirror backend responses,
 * project files, or shared UI state used by the world code.
 */
import type { EvidenceAnchor } from '../search/story-memory.types';
import type { ProjectWorkspace, WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';

/** Author-recorded knowledge, directed relationships and causes, scoped to a single fact. */
export interface FactStoryContext {
  known_by: { entry_id: string; learned_year: number; learned_order?: number | null }[];
  relationships: { entry_id: string; label: string }[];
  caused_by: { entry_id: string; fact_id: string }[];
}

/**
 * Describes the World Entry Fact Draft shape used by the Edit world entries workflow.
 */
export interface WorldEntryFactDraft {
  id?: string | null;
  predicate: string;
  value: string;
  source?: string | null;
  provenance?: EvidenceAnchor | null;
  story_context?: FactStoryContext | null;
  status?: string | null;
  valid_from?: number | null;
  valid_to?: number | null;
  valid_from_order?: number | null;
  valid_to_order?: number | null;
  confidence?: number | null;
}

/**
 * Describes the World Entry Details shape used by the Edit world entries workflow.
 */
export interface WorldEntryDetails {
  disk_version?: string;
  metadata_version?: string;
  facts_version?: string;
  assessments?: {
    classification: string;
    eligible: boolean;
    viewpoint_known: boolean;
    reason: string;
  }[];
  entry: WorkspaceWorldEntry;
  notes: string;
  facts: WorldEntryFactDraft[];
  workspace: ProjectWorkspace;
}

/** Single-entry acknowledgement, independent of workspace and fact projections. */
export interface WorldTabSnapshot {
  disk_version: string;
  metadata_version: string;
  facts_version: string;
  entry: WorkspaceWorldEntry;
  notes: string;
  fact_count: number;
  citation_count: number;
}

/**
 * Describes the World Entry Draft shape used by the Edit world entries workflow.
 */
export interface WorldEntryDraft {
  categoryId: string;
  name: string;
  aliases: string[];
  status: string;
  summary: string;
  notes: string;
  facts: WorldEntryFactDraft[];
}

/**
 * Describes the Save World Entry Input shape used by the Edit world entries workflow.
 */
export interface SaveWorldEntryInput extends WorldEntryDraft {
  entryId: string;
  projectId?: string;
  resolvedRoot?: string;
  diskVersion?: string | null;
  revisionSource?: string | null;
  revisionSummary?: string | null;
}

/**
 * Describes the World Entry Edit Proposal shape used by the Edit world entries workflow.
 */
export interface WorldEntryEditProposal {
  expected_disk_version?: string | null;
  id: string;
  entry_id: string;
  instruction: string;
  summary?: string | null;
  notes?: string | null;
  facts: WorldEntryFactDraft[];
  status: 'proposed' | 'accepted' | 'rejected' | string;
}

/**
 * Describes the World Entry Edit Proposal Result shape used by the Edit world entries
 * workflow.
 */
export interface WorldEntryEditProposalResult {
  proposal: WorldEntryEditProposal;
}
