/**
 * Renders the Empty State interface for the shared frontend feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { ReactNode } from 'react';

/**
 * Describes the Empty State Props shape used by the Empty State workflow.
 */
interface EmptyStateProps {
  title: string;
  message: string;
  action?: ReactNode;
}

/**
 * Renders or coordinates Empty State for the Empty State UI flow.
 */
export function EmptyState({ title, message, action }: EmptyStateProps) {
  return (
    <section aria-label={title}>
      <h2>{title}</h2>
      <p>{message}</p>
      {action}
    </section>
  );
}
