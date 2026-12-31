/**
 * Wraps Tauri command calls for Edit world entries. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  FactStoryContext,
  SaveWorldEntryInput,
  WorldEntryDetails,
  WorldEntryDraft,
  WorldEntryEditProposal,
  WorldEntryEditProposalResult,
  WorldTabSnapshot,
} from './edit-world-entries.types';

/** Conflict confirmation validates all citations against saved sources and open drafts. */
export function readWorldTab(
  projectPath: string,
  entryId: string,
  projectId: string,
  resolvedRoot?: string,
  review?: {
    diskVersion: string;
    loadedDocuments: import('../search/project-search.types').SearchLoadedDocument[];
  },
): Promise<WorldTabSnapshot> {
  return invokeCommand('read_world_tab', {
    request: { project_path: projectPath, entry_id: entryId },
    guard: {
      expected_project_id: projectId,
      expected_root: resolvedRoot,
      expected_disk_version: review?.diskVersion,
    },
    ...(review
      ? {
          loadedDocuments: review.loadedDocuments.map((doc) => ({
            story_id: doc.storyId,
            document_id: doc.documentId,
            title: doc.title,
            content: doc.content,
            target_type: doc.targetType,
          })),
        }
      : {}),
  });
}

/** The editor owns only the reviewed title and notes. Other sidecars stay on disk. */
export function saveWorldNotes(
  projectPath: string,
  input: Pick<
    SaveWorldEntryInput,
    | 'entryId'
    | 'name'
    | 'notes'
    | 'diskVersion'
    | 'revisionSource'
    | 'revisionSummary'
    | 'resolvedRoot'
  > & { projectId: string },
): Promise<WorldTabSnapshot> {
  return invokeCommand('save_world_notes', {
    request: {
      project_path: projectPath,
      entry_id: input.entryId,
      name: input.name,
      notes: input.notes,
    },
    guard: {
      expected_project_id: input.projectId,
      expected_root: input.resolvedRoot,
      expected_disk_version: input.diskVersion,
      revision_source: input.revisionSource ?? null,
      revision_summary: input.revisionSummary ?? null,
    },
  });
}

/** Desktop reads and reviews require the original project identity, even for identical copies. */
export interface WorldOwner {
  project_id: string;
  resolved_root?: string;
}

/** The native command rejects missing identities. Standalone component tests can omit a host. */
function ownership(owner?: WorldOwner) {
  return owner
    ? { guard: { expected_project_id: owner.project_id, expected_root: owner.resolved_root } }
    : {};
}

/** Read the reviewed entry and its workspace under the same native lock. */
export function readWorldEntry(
  projectPath: string,
  entryId: string,
  temporal?: import('../search/story-memory.types').ScenePolicy,
  owner?: WorldOwner,
): Promise<WorldEntryDetails> {
  return invokeCommand<WorldEntryDetails>('read_world_entry', {
    ...ownership(owner),
    ...(temporal ? { temporal } : {}),
    request: {
      project_path: projectPath,
      entry_id: entryId,
    },
  });
}

/** Every decision identifies the proposal and the file version the author actually reviewed. */
export function reviewWorldFact(
  projectPath: string,
  entryId: string,
  version: string,
  decision:
    | { action: 'accept' | 'reject' | 'withdraw'; fact_id: string }
    | ({ action: 'timing'; fact_id: string } & import('./chronology').FactTiming)
    | {
        action: 'context';
        fact_id: string;
        story_context: FactStoryContext;
        cause_versions: Record<string, string>;
      }
    | {
        action: 'propose';
        predicate: string;
        value: string;
        source: string;
        valid_from: number | null;
        valid_to: number | null;
        valid_from_order?: number | null;
        valid_to_order?: number | null;
        provenance?: import('../search/story-memory.types').EvidenceAnchor | null;
      },
  loadedDocuments?: import('../search/project-search.types').SearchLoadedDocument[],
  owner?: WorldOwner,
): Promise<WorldEntryDetails> {
  return invokeCommand<WorldEntryDetails>('review_world_fact', {
    ...ownership(owner),
    ...(loadedDocuments?.length
      ? {
          loadedDocuments: loadedDocuments.map((d) => ({
            story_id: d.storyId,
            document_id: d.documentId,
            title: d.title,
            content: d.content,
            target_type: d.targetType,
          })),
        }
      : {}),
    request: {
      project_path: projectPath,
      entry_id: entryId,
      expected_disk_version: version,
      ...decision,
    },
  });
}

/**
 * Performs the update World Entry operation used by the Edit world entries workflow.
 */
export function updateWorldEntry(
  projectPath: string,
  input: SaveWorldEntryInput,
): Promise<WorldEntryDetails> {
  return invokeCommand<WorldEntryDetails>('update_world_entry', {
    ...(input.diskVersion || input.revisionSource || input.revisionSummary
      ? {
          guard: {
            expected_project_id: input.projectId,
            expected_root: input.resolvedRoot,
            expected_disk_version: input.diskVersion ?? null,
            revision_source: input.revisionSource ?? null,
            revision_summary: input.revisionSummary ?? null,
          },
        }
      : {}),
    request: {
      project_path: projectPath,
      entry_id: input.entryId,
      category_id: input.categoryId,
      name: input.name,
      aliases: input.aliases,
      status: input.status,
      summary: input.summary,
      notes: input.notes,
      facts: input.facts,
    },
  });
}

/**
 * Performs the propose World Entry Edit operation used by the Edit world entries workflow.
 */
export function proposeWorldEntryEdit(
  projectPath: string,
  entryId: string,
  instruction: string,
  draft: WorldEntryDraft | null,
): Promise<WorldEntryEditProposalResult> {
  return invokeCommand<WorldEntryEditProposalResult>('propose_world_entry_edit', {
    request: {
      project_path: projectPath,
      entry_id: entryId,
      instruction,
      draft: draft
        ? {
            category_id: draft.categoryId,
            name: draft.name,
            aliases: draft.aliases,
            status: draft.status,
            summary: draft.summary,
            notes: draft.notes,
            facts: draft.facts,
          }
        : null,
    },
  });
}

/**
 * Performs the accept World Entry Edit Proposal operation used by the Edit world entries
 * workflow.
 */
export function acceptWorldEntryEditProposal(
  projectPath: string,
  proposal: WorldEntryEditProposal,
): Promise<WorldEntryDetails> {
  return invokeCommand<WorldEntryDetails>('accept_world_entry_edit_proposal', {
    ...(proposal.expected_disk_version ? { reviewedId: proposal.id } : {}),
    request: {
      project_path: projectPath,
      proposal,
    },
  });
}

/**
 * Performs the reject World Entry Edit Proposal operation used by the Edit world entries
 * workflow.
 */
export function rejectWorldEntryEditProposal(
  proposal: WorldEntryEditProposal,
): Promise<WorldEntryEditProposalResult> {
  return invokeCommand<WorldEntryEditProposalResult>('reject_world_entry_edit_proposal', {
    request: {
      proposal,
    },
  });
}
