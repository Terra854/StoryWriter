/**
 * Wraps Tauri command calls for Confirm destructive actions. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  DestructiveActionConfirmation,
  DestructiveActionInput,
} from './confirm-destructive-actions.types';

/**
 * Describes the Destructive Action Confirmation Response shape used by the Confirm destructive
 * actions workflow.
 */
interface DestructiveActionConfirmationResponse {
  required: boolean;
  title: string;
  message: string;
  confirm_label: string;
  cancel_label: string;
}

/** Calls the backend command that performs the load destructive action confirmation workflow. */
export async function loadDestructiveActionConfirmation(
  input: DestructiveActionInput,
): Promise<DestructiveActionConfirmation> {
  const response = await invokeCommand<DestructiveActionConfirmationResponse>(
    'destructive_action_confirmation',
    {
      request: {
        action_type: input.type,
        label: input.label,
        dirty: input.dirty ?? false,
        child_count: input.childCount ?? 0,
      },
    },
  );

  return {
    type: input.type,
    title: response.title,
    message: response.message,
    confirmLabel: response.confirm_label,
    cancelLabel: response.cancel_label,
  };
}
