/**
 * Renders the Feedback Center interface for the shared frontend feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { ReactNode } from 'react';

/**
 * Describes the Feedback Center Props shape used by the Feedback Center workflow.
 */
interface FeedbackCenterProps {
  message?: ReactNode;
  error?: ReactNode;
  disabledReason?: ReactNode;
  unsavedChangeStatus?: ReactNode;
  worldEntryEditStatus?: ReactNode;
  timeAwareWorldStateStatus?: ReactNode;
  calendarConfigurationStatus?: ReactNode;
  timelineEventsStatus?: ReactNode;
  inlineEntityLinkStatus?: ReactNode;
  entityPeekCardStatus?: ReactNode;
  contextPinStatus?: ReactNode;
  contextSuggestionStatus?: ReactNode;
  contextBudgetStatus?: ReactNode;
  contextAssemblyStatus?: ReactNode;
  contextSelectionStatus?: ReactNode;
  inlineContinuityWarningStatus?: ReactNode;
  contextPanelStatus?: ReactNode;
  assistantChatStatus?: ReactNode;
  keyboardShortcutStatus?: ReactNode;
  modelProfileStatus?: ReactNode;
  modelCapabilityStatus?: ReactNode;
  instructionPackStatus?: ReactNode;
  structuredResponseStatus?: ReactNode;
  responseRecoveryStatus?: ReactNode;
  longFormHarnessStatus?: ReactNode;
  emptyStateStatus?: ReactNode;
  errorRecoveryStatus?: ReactNode;
  destructiveActionStatus?: ReactNode;
  toastFeedbackStatus?: ReactNode;
  accessibilityStatus?: ReactNode;
}

/**
 * Renders or coordinates Feedback Center for the Feedback Center UI flow.
 */
export function FeedbackCenter({
  message,
  error,
  disabledReason,
  unsavedChangeStatus,
  worldEntryEditStatus,
  timeAwareWorldStateStatus,
  calendarConfigurationStatus,
  timelineEventsStatus,
  inlineEntityLinkStatus,
  entityPeekCardStatus,
  contextPinStatus,
  contextSuggestionStatus,
  contextBudgetStatus,
  contextAssemblyStatus,
  contextSelectionStatus,
  inlineContinuityWarningStatus,
  contextPanelStatus,
  assistantChatStatus,
  keyboardShortcutStatus,
  modelProfileStatus,
  modelCapabilityStatus,
  instructionPackStatus,
  structuredResponseStatus,
  responseRecoveryStatus,
  longFormHarnessStatus,
  emptyStateStatus,
  errorRecoveryStatus,
  destructiveActionStatus,
  toastFeedbackStatus,
  accessibilityStatus,
}: FeedbackCenterProps) {
  const body =
    error ??
    disabledReason ??
    unsavedChangeStatus ??
    worldEntryEditStatus ??
    timeAwareWorldStateStatus ??
    calendarConfigurationStatus ??
    timelineEventsStatus ??
    inlineEntityLinkStatus ??
    entityPeekCardStatus ??
    contextPinStatus ??
    contextSuggestionStatus ??
    contextBudgetStatus ??
    contextAssemblyStatus ??
    contextSelectionStatus ??
    inlineContinuityWarningStatus ??
    contextPanelStatus ??
    assistantChatStatus ??
    keyboardShortcutStatus ??
    modelProfileStatus ??
    modelCapabilityStatus ??
    instructionPackStatus ??
    structuredResponseStatus ??
    responseRecoveryStatus ??
    longFormHarnessStatus ??
    emptyStateStatus ??
    errorRecoveryStatus ??
    destructiveActionStatus ??
    toastFeedbackStatus ??
    accessibilityStatus ??
    message;
  if (!body) {
    return null;
  }

  return (
    <div
      role={error ? 'alert' : 'status'}
      className={error ? 'feedback-center error' : 'feedback-center'}
    >
      {body}
    </div>
  );
}
