/** Presents the exact retrieved words independently of model-generated claims. */
import type { EvidenceAnchor, SourceExcerpt } from './story-memory.types';

/** Share the same owner and provenance labels across chat, audit and disclosure. */
function evidenceLabel(anchor: EvidenceAnchor) {
  return [anchor.story_name, anchor.title, anchor.field === 'body' ? null : anchor.field]
    .filter(Boolean)
    .join(' · ');
}

/** Each excerpt opens only through the shell's version-aware navigation guard. */
export function SourceEvidence({
  evidence,
  onOpenCitation,
  action = 'Open source',
  heading = 'Sent excerpts',
}: {
  evidence?: SourceExcerpt[];
  onOpenCitation?: (anchor: EvidenceAnchor) => void;
  action?: string;
  heading?: string;
}) {
  if (!evidence?.length) return null;
  return (
    <section className="story-memory-evidence" aria-label="Source passages">
      <strong>{heading}</strong>
      {evidence.map(({ anchor, reason }, index) => (
        <div key={index} className="story-memory-passage">
          <button
            type="button"
            className="audit-diff-toggle audit-locate-toggle"
            disabled={!onOpenCitation}
            onClick={() => onOpenCitation?.(anchor)}
          >
            {action} {index + 1} · {evidenceLabel(anchor)}
          </button>
          <blockquote>{anchor.quote}</blockquote>
          <small>{reason}</small>
        </div>
      ))}
    </section>
  );
}
