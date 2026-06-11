/**
 * Renders the Diff Review interface for the shared frontend feature. Components here translate
 * props and store state into author-facing controls.
 */
export interface DiffReviewProps {
  original: string;
  proposed: string;
  onAccept: () => void;
  onReject: () => void;
}

/**
 * Renders or coordinates Diff Review for the Diff Review UI flow.
 */
export function DiffReview({ original, proposed, onAccept, onReject }: DiffReviewProps) {
  return (
    <section aria-label="Review proposed change">
      <pre>{original}</pre>
      <pre>{proposed}</pre>
      <button type="button" onClick={onAccept}>
        Accept
      </button>
      <button type="button" onClick={onReject}>
        Reject
      </button>
    </section>
  );
}
