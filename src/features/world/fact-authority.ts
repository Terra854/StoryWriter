/** Check cited support separately from a fact's authority. Readers never decide canon. */
import { useEffect, useMemo, useState } from 'react';
import { validateStoryEvidence } from '../search/project-search.api';
import type { SearchLoadedDocument } from '../search/project-search.types';
import type { EvidenceAnchor, EvidenceValidation } from '../search/story-memory.types';
import { earlier } from './chronology';
import type { WorldEntryDetails, WorldEntryFactDraft } from './edit-world-entries.types';

/** Mirror the research policy's inclusive intervals. Unknown bounds cannot rule out a dispute.
 * This is only an advisory preview. The guarded save recomputes authority on native records. */
export function conflictingFacts(candidate: WorldEntryFactDraft, facts: WorldEntryFactDraft[]) {
  const key = candidate.predicate.trim().toLowerCase();
  return facts.filter(
    (other) =>
      (other.status === 'accepted' || other.status === 'canon') &&
      other.predicate.trim().toLowerCase() === key &&
      other.value !== candidate.value &&
      !earlier(
        other.valid_to,
        other.valid_to_order,
        candidate.valid_from,
        candidate.valid_from_order,
      ) &&
      !earlier(
        candidate.valid_to,
        candidate.valid_to_order,
        other.valid_from,
        other.valid_from_order,
      ),
  );
}

type Status = EvidenceValidation['results'][number]['status'] | 'unavailable' | 'checking';
const labels: Record<Status, string> = {
  checking: 'Checking…',
  current: 'Current',
  relocated: 'Moved or revised',
  missing: 'Source missing',
  changed: 'Quotation changed',
  ambiguous: 'Ambiguous match',
  unavailable: 'Check unavailable',
};

/** Compare only the sources cited in this entry. In particular, a blank draft is meaningful. */
function isOpenSource(document: SearchLoadedDocument, anchor: EvidenceAnchor) {
  const source = anchor.source;
  const kind =
    document.targetType ?? (document.storyId === 'world-entry' ? 'world_entry' : 'manuscript');
  return (
    source.kind === kind &&
    source.document_id === document.documentId &&
    (source.kind === 'world_entry' || source.story_id === document.storyId)
  );
}

/** Preserve native order to distinguish multiple quotations of the same source. A read failure
 * is an unknown result, with no fallback to a prior positive assertion. */
async function check(
  path: string,
  citations: EvidenceAnchor[],
  overlays: SearchLoadedDocument[] = [],
) {
  const results = new Map<EvidenceAnchor, Status>();
  if (!citations.length) return results;
  try {
    const response = await validateStoryEvidence(path, citations, [], overlays);
    if (response.results.length !== citations.length) return results;
    citations.forEach((anchor, index) => {
      const row = response.results[index];
      if (row.status === 'current' && !row.anchor) return;
      results.set(anchor, row.status);
    });
  } catch {
    // Review stays available, including deliberate withdrawal of a claim with a missing source.
  }
  return results;
}

/** Validate all active citations together on load, refresh or overlay changes. Never reuse
 * support across versions or let a late check publish into a newer entry. */
export function useFactSupport(
  path: string,
  details: WorldEntryDetails | null,
  documents?: SearchLoadedDocument[],
) {
  const input = useMemo(() => {
    const citations = (details?.facts ?? []).flatMap((fact) =>
      (fact.status === 'accepted' || fact.status === 'canon') &&
      fact.provenance &&
      fact.provenance.source.project_id === details?.entry.project_id
        ? [fact.provenance]
        : [],
    );
    const overlays = documents?.filter((doc) => citations.some((a) => isOpenSource(doc, a))) ?? [];
    const open = citations.filter((a) => overlays.some((doc) => isOpenSource(doc, a)));
    return {
      path,
      citations,
      overlays,
      open,
      cited: new Set(citations),
      openSources: new Set(open),
    };
  }, [path, details, documents]);
  const [proof, setProof] = useState<{
    input: typeof input;
    saved: Map<EvidenceAnchor, Status>;
    drafts: Map<EvidenceAnchor, Status>;
  }>();
  useEffect(() => {
    if (!input.citations.length) return;
    let live = true;
    // The active tab is part of the overlay list. Coalesce rapid keystrokes into a
    // single read, while removing the previous result from view immediately.
    const timer = window.setTimeout(() => {
      void Promise.all([
        check(input.path, input.citations),
        check(input.path, input.open, input.overlays),
      ]).then(([saved, drafts]) => {
        if (live) setProof({ input, saved, drafts });
      });
    }, 150);
    return () => {
      live = false;
      window.clearTimeout(timer);
    };
  }, [input]);
  return (anchor: EvidenceAnchor) => {
    const valid = proof?.input === input;
    const saved = !input.cited.has(anchor)
      ? 'unavailable'
      : valid
        ? (proof.saved.get(anchor) ?? 'unavailable')
        : 'checking';
    const draft = valid ? (proof.drafts.get(anchor) ?? 'unavailable') : 'checking';
    return { saved: labels[saved], draft: input.openSources.has(anchor) ? labels[draft] : null };
  };
}
