/**
 * Renders the Unsaved change indicators interface for the editor feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { UnsavedChangeIndicator } from './unsaved-change-indicators.types';

/**
 * Describes the Unsaved Change Indicator View Props shape used by the Unsaved change
 * indicators workflow.
 */
interface UnsavedChangeIndicatorViewProps {
  indicator: UnsavedChangeIndicator;
  compact?: boolean;
  showClean?: boolean;
}

/**
 * Renders or coordinates Unsaved Change Indicator View for the Unsaved change indicators UI
 * flow.
 */
export function UnsavedChangeIndicatorView({
  indicator,
  compact = false,
  showClean = true,
}: UnsavedChangeIndicatorViewProps) {
  if (!showClean && indicator.status === 'clean') return null;

  return (
    <span
      className={`unsaved-indicator ${indicator.status}${compact ? ' compact' : ''}`}
      role="status"
      aria-live="polite"
      aria-label={indicator.ariaLabel}
      title={indicator.ariaLabel}
    >
      <span className="unsaved-indicator-dot" aria-hidden="true" />
      {!compact && <span>{indicator.label}</span>}
    </span>
  );
}
