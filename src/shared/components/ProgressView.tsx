/**
 * Renders the Progress View interface for the shared frontend feature. Components here
 * translate props and store state into author-facing controls.
 */
interface ProgressViewProps {
  message: string;
  completed?: number;
  total?: number;
}

/**
 * Renders or coordinates Progress View for the Progress View UI flow.
 */
export function ProgressView({ message, completed, total }: ProgressViewProps) {
  const value = total ? Math.round(((completed ?? 0) / total) * 100) : undefined;

  return (
    <div role="status">
      <span>{message}</span>
      {value !== undefined && <progress value={value} max={100} />}
    </div>
  );
}
