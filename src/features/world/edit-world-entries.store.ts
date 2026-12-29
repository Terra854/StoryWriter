/**
 * Owns client-side state transitions for Edit world entries. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { OpenDocumentTabInput } from '../editor/multiple-document-tabs.types';

import type {
  WorldEntryDetails,
  WorldEntryDraft,
  WorldEntryEditProposal,
  WorldEntryFactDraft,
} from './edit-world-entries.types';

/**
 * Performs the world Entry Details To Draft operation used by the Edit world entries workflow.
 */
export function worldEntryDetailsToDraft(details: WorldEntryDetails): WorldEntryDraft {
  return normalizeWorldEntryDraft({
    categoryId: details.entry.category_id,
    name: details.entry.name,
    aliases: details.entry.aliases ?? [],
    status: details.entry.status || 'draft',
    summary: details.entry.summary ?? '',
    notes: details.notes ?? '',
    facts: details.facts ?? [],
  });
}

/**
 * Performs the world Entry Details To Document Input operation used by the Edit world entries
 * workflow.
 */
export function worldEntryDetailsToDocumentInput(details: WorldEntryDetails): OpenDocumentTabInput {
  const notes = details.notes ?? '';
  return {
    kind: 'worldEntry',
    storyId: null,
    documentId: null,
    entryId: details.entry.id,
    title: details.entry.name,
    content: notes,
    wordCount: countWords(notes),
    sceneCount: countScenes(notes),
    lastSavedAt: null,
  };
}

/**
 * Performs the fallback World Entry Draft operation used by the Edit world entries workflow.
 */
export function fallbackWorldEntryDraft(entry: {
  categoryId: string;
  name: string;
  status: string;
  summary: string;
}): WorldEntryDraft {
  return normalizeWorldEntryDraft({
    categoryId: entry.categoryId,
    name: entry.name,
    aliases: [],
    status: entry.status || 'draft',
    summary: entry.summary || '',
    notes: '',
    facts: [],
  });
}

/**
 * Performs the normalize World Entry Draft operation used by the Edit world entries workflow.
 */
export function normalizeWorldEntryDraft(draft: WorldEntryDraft): WorldEntryDraft {
  return {
    categoryId: draft.categoryId.trim(),
    name: draft.name.trim(),
    aliases: uniqueTrimmed(draft.aliases),
    status: (draft.status || 'draft').trim().toLowerCase(),
    summary: draft.summary.trim(),
    notes: draft.notes.replace(/\s+$/u, ''),
    facts: draft.facts
      .map(normalizeFactDraft)
      .filter((fact) => fact.predicate.length > 0 || fact.value.length > 0),
  };
}

/**
 * Performs the is World Entry Draft Dirty operation used by the Edit world entries workflow.
 */
export function isWorldEntryDraftDirty(
  initial: WorldEntryDraft | null,
  draft: WorldEntryDraft,
): boolean {
  if (!initial) return false;
  return (
    JSON.stringify(normalizeWorldEntryDraft(initial)) !==
    JSON.stringify(normalizeWorldEntryDraft(draft))
  );
}

/**
 * Performs the apply World Entry Proposal operation used by the Edit world entries workflow.
 */
export function applyWorldEntryProposal(
  draft: WorldEntryDraft,
  proposal: WorldEntryEditProposal,
): WorldEntryDraft {
  return normalizeWorldEntryDraft({
    ...draft,
    summary: proposal.summary ?? draft.summary,
    notes: proposal.notes ?? draft.notes,
    facts: proposal.facts.length > 0 ? proposal.facts : draft.facts,
  });
}

/**
 * Performs the aliases From Text operation used by the Edit world entries workflow.
 */
export function aliasesFromText(value: string): string[] {
  return uniqueTrimmed(value.split(','));
}

/**
 * Performs the normalize Fact Draft operation used by the Edit world entries workflow.
 */
function normalizeFactDraft(fact: WorldEntryFactDraft): WorldEntryFactDraft {
  return {
    // Ordinary note edits must preserve reviewed evidence and author-owned connections.
    ...(fact.provenance ? { provenance: fact.provenance } : {}),
    ...(fact.story_context ? { story_context: fact.story_context } : {}),
    id: fact.id?.trim() || null,
    predicate: fact.predicate.trim(),
    value: fact.value.trim(),
    source: fact.source?.trim() || 'inferred',
    status: fact.status?.trim().toLowerCase() || 'accepted',
    valid_from: fact.valid_from ?? null,
    valid_to: fact.valid_to ?? null,
    ...(fact.valid_from_order != null ? { valid_from_order: fact.valid_from_order } : {}),
    ...(fact.valid_to_order != null ? { valid_to_order: fact.valid_to_order } : {}),
    confidence: fact.confidence ?? 1,
  };
}

/**
 * Performs the unique Trimmed operation used by the Edit world entries workflow.
 */
function uniqueTrimmed(values: string[]): string[] {
  const seen = new Set<string>();
  return values.flatMap((value) => {
    const trimmed = value.trim();
    const key = trimmed.toLowerCase();
    if (!trimmed || seen.has(key)) return [];
    seen.add(key);
    return [trimmed];
  });
}

/**
 * Performs the count Words operation used by the Edit world entries workflow.
 */
function countWords(content: string): number {
  return content.match(/[\p{L}\p{N}]+(?:['’][\p{L}\p{N}]+)*/gu)?.length ?? 0;
}

/**
 * Performs the count Scenes operation used by the Edit world entries workflow.
 */
function countScenes(content: string): number {
  return content.split('\n').filter((line) => {
    const trimmed = line.trimStart();
    return trimmed.startsWith('# ') || trimmed.startsWith('## ');
  }).length;
}
