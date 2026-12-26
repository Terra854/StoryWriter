/**
 * Wraps Tauri command calls for Edit world entries. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  SaveWorldEntryInput,
  WorldEntryDetails,
  WorldEntryDraft,
  WorldEntryEditProposal,
  WorldEntryEditProposalResult,
} from './edit-world-entries.types';

/**
 * Performs the read World Entry operation used by the Edit world entries workflow.
 */
export function readWorldEntry(projectPath: string, entryId: string): Promise<WorldEntryDetails> {
  return invokeCommand<WorldEntryDetails>('read_world_entry', {
    request: {
      project_path: projectPath,
      entry_id: entryId,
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
