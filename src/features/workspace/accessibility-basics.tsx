/**
 * Renders the Accessibility basics interface for the workspace feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { AccessibilityBasicsReport } from './accessibility-basics.types';

/**
 * Describes the Accessibility Basics View Props shape used by the Accessibility basics
 * workflow.
 */
interface AccessibilityBasicsViewProps {
  report: AccessibilityBasicsReport;
}

/**
 * Renders or coordinates Accessibility Basics View for the Accessibility basics UI flow.
 */
export function AccessibilityBasicsView({ report }: AccessibilityBasicsViewProps) {
  return (
    <section className="accessibility-basics" aria-label="Accessibility basics">
      <header>
        <strong>Accessibility basics</strong>
        <span>
          {report.passCount} pass · {report.warningCount} warnings · {report.failCount} failures
        </span>
      </header>
      <ul>
        {report.checks.map((check) => (
          <li key={check.id} data-status={check.status}>
            <span>{check.label}</span>
            {check.recovery && <em>{check.recovery}</em>}
          </li>
        ))}
      </ul>
    </section>
  );
}
