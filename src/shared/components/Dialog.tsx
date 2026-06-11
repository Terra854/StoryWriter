/**
 * Renders the Dialog interface for the shared frontend feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { ReactNode } from 'react';

/**
 * Describes the Dialog Props shape used by the Dialog workflow.
 */
interface DialogProps {
  open: boolean;
  title: string;
  children: ReactNode;
  onClose: () => void;
}

/**
 * Renders or coordinates Dialog for the Dialog UI flow.
 */
export function Dialog({ open, title, children, onClose }: DialogProps) {
  if (!open) return null;

  return (
    <div role="dialog" aria-modal="true" aria-labelledby="dialog-title">
      <h2 id="dialog-title">{title}</h2>
      <button type="button" onClick={onClose} aria-label="Close dialog">
        Close
      </button>
      {children}
    </div>
  );
}
