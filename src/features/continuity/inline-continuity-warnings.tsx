/**
 * Renders the Inline continuity warnings interface for the continuity feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { ContinuityIssue } from './continuity-audit.types';
import type { InlineContinuityWarning } from './inline-continuity-warnings.types';

/**
 * Describes the Inline Continuity Warning Summary Props shape used by the Inline continuity
 * warnings workflow.
 */
interface InlineContinuityWarningSummaryProps {
  warning: InlineContinuityWarning | null;
  issue?: ContinuityIssue | null;
  relatedEntries?: Array<{ id: string; name: string; summary?: string | null }>;
}

/**
 * Renders or coordinates Inline Continuity Warning Summary for the Inline continuity warnings
 * UI flow.
 */
export function InlineContinuityWarningSummary({
  warning,
  relatedEntries = [],
}: InlineContinuityWarningSummaryProps) {
  if (!warning) return null;

  return (
    <section className="inline-continuity-summary" aria-label="Selected continuity warning">
      <div className="ctx-section-head">
        <span>Continuity check</span>
        <span>Audit rating · {warning.severity}</span>
      </div>
      <div className={`audit-card ${severityClass(warning.severity)} selected`}>
        <div className="aud-body">
          <div className="aud-line">
            <strong>Model interpretation</strong>
            <span>{warning.message}</span>
          </div>
          {/* The projection strips unsupported advice. Never recover it from the raw finding. */}
          {warning.suggestedAction && (
            <div className="aud-line audit-suggestion">
              <strong>Model suggestion</strong>
              <span>{warning.suggestedAction}</span>
            </div>
          )}
        </div>
      </div>
      {relatedEntries.length > 0 && (
        <div className="selected-warning-sources">
          {relatedEntries.map((entry) => (
            <div key={entry.id} className="project-context-card compact">
              <div>
                <strong>{entry.name}</strong>
                <span>{entry.summary || 'Related world entry'}</span>
              </div>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

/**
 * Renders or coordinates severity Class for the Inline continuity warnings UI flow.
 */
function severityClass(severity: string): string {
  if (severity === 'High') return 'sev-high';
  if (severity === 'Info') return 'sev-info';
  return 'sev-warning';
}
