/** Carry local citation versions with chat and selection proposals until the author accepts. */
import { validateStoryEvidence } from '../features/search/project-search.api';
import {
  responseEvidence,
  type EvidenceAnchor,
  type SourceDependency,
} from '../features/search/story-memory.types';
import type { SearchLoadedDocument } from '../features/search/project-search.types';

/** This is local review state. Never put it in the conversation history sent to a model. */
interface EditEvidence {
  anchors: EvidenceAnchor[];
  dependencies: SourceDependency[];
  interpretation?: string;
}

/** The desktop replaces model metadata with its own actual rendered context before returning. */
export function bindEditEvidence(
  metadata: Record<string, unknown> | undefined,
  interpretation?: string,
): EditEvidence {
  return {
    anchors: responseEvidence(metadata?.evidence).map((item) => item.anchor),
    dependencies: Array.isArray(metadata?.evidence_dependencies)
      ? metadata.evidence_dependencies
      : [],
    interpretation,
  };
}

/** A relocated passage is sufficient for reading but no longer authorizes an edit. */
export async function checkEditEvidence(
  path: string,
  binding: EditEvidence,
  interpretation: string | undefined,
  documents: SearchLoadedDocument[],
) {
  if (binding.interpretation !== interpretation) return false;
  if (!binding.anchors.length && !binding.dependencies.length) return true;
  try {
    const outcome = await validateStoryEvidence(
      path,
      binding.anchors,
      binding.dependencies,
      documents,
    );
    return (
      outcome.dependencies_current &&
      outcome.results.length === binding.anchors.length &&
      outcome.results.every((item) => item.status === 'current' && item.anchor)
    );
  } catch {
    return false;
  }
}
