/** Shared wire types for local lookup, approved context and cross-document evidence review. */

/** Project-qualified owner. A fact uses its parent entry ID and its own field identifier. */
export interface SourceKey {
  project_id: string;
  kind: 'manuscript' | 'world_entry' | 'world_fact' | 'timeline_event';
  story_id: string | null;
  document_id: string;
}

/** Exact half-open UTF-16 positions and original context used to check a jump after edits. */
export interface EvidenceAnchor {
  source: SourceKey;
  version: string;
  field: string;
  start: number;
  end: number;
  quote: string;
  before: string;
  after: string;
  title: string;
  story_name: string | null;
}

/** An additional field whose version affects the meaning or freshness of a finding. */
export interface SourceDependency {
  source: SourceKey;
  field: string;
  version: string;
  /** The original approval context travels with the fact through independent review groups. */
  authority?: ScenePolicy;
}

/** Only a deliberate scene cutoff constrains dates. A viewpoint is never proof of knowledge. */
export interface ScenePolicy {
  mode: 'research' | 'scene';
  cutoff?: number | null;
  cutoff_order?: number | null;
  viewpoint_id?: string | null;
}

/** A locally extracted, versioned excerpt and its retrieval rationale. */
export interface SourceExcerpt {
  anchor: EvidenceAnchor;
  reason: string;
}

/** Authoritative resolution results preserve the order of the requested anchors. */
export interface EvidenceValidation {
  results: Array<{
    status: 'current' | 'relocated' | 'changed' | 'missing' | 'ambiguous';
    anchor: EvidenceAnchor | null;
  }>;
  dependencies_current: boolean;
}

/** Discard malformed extension data before React tries to render an excerpt from a reply. */
export function responseEvidence(raw: unknown): SourceExcerpt[] {
  if (!Array.isArray(raw)) return [];
  return raw.filter((row): row is SourceExcerpt => {
    const anchor = row?.anchor;
    return (
      typeof row?.reason === 'string' &&
      typeof anchor?.quote === 'string' &&
      !!anchor.quote &&
      typeof anchor.title === 'string' &&
      typeof anchor.field === 'string' &&
      (typeof anchor.story_name === 'string' || anchor.story_name == null) &&
      typeof anchor.version === 'string' &&
      Number.isInteger(anchor.start) &&
      anchor.start >= 0 &&
      anchor.end === anchor.start + anchor.quote.length &&
      typeof anchor.source?.project_id === 'string' &&
      typeof anchor.source?.document_id === 'string'
    );
  });
}
