/**
 * Renders the Confirm Dialog interface for the shared frontend feature. Components here
 * translate props and store state into author-facing controls.
 */
import { Dialog } from './Dialog';

/**
 * Describes the Confirm Dialog Props shape used by the Confirm Dialog workflow.
 */
interface ConfirmDialogProps {
  open: boolean;
  title: string;
  message: string;
  confirmLabel: string;
  onConfirm: () => void;
  onCancel: () => void;
}

/**
 * Renders or coordinates Confirm Dialog for the Confirm Dialog UI flow.
 */
export function ConfirmDialog({
  open,
  title,
  message,
  confirmLabel,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  return (
    <Dialog open={open} title={title} onClose={onCancel}>
      <p>{message}</p>
      <button type="button" onClick={onCancel}>
        Cancel
      </button>
      <button type="button" onClick={onConfirm}>
        {confirmLabel}
      </button>
    </Dialog>
  );
}
