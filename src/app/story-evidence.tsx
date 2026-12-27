/** Read-only evidence for structured fields outside the manuscript editor. */
import { useRef, useEffect } from 'react';
import type { EvidenceAnchor } from '../features/search/story-memory.types';

/** Show the verified field at its owner when there is no editable manuscript range to select. */
export function FocusedEvidence({ anchor }: { anchor?: EvidenceAnchor | null }) {
  const target = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!anchor) return;
    target.current?.focus();
    target.current?.scrollIntoView?.({ block: 'nearest' });
  }, [anchor]);
  if (!anchor) return null;
  return (
    <div className="story-evidence-field" ref={target} tabIndex={-1} aria-label="Matched field">
      <strong>
        {anchor.title} · {anchor.field.split(':')[0]}
      </strong>
      <div>
        {anchor.before}
        <mark>{anchor.quote}</mark>
        {anchor.after}
      </div>
    </div>
  );
}
