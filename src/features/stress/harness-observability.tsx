/**
 * Renders the Harness observability interface for the stress feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useMemo, useState } from 'react';

import { Icon } from '../../app/storywriter-ui/icons';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { buildHarnessObservabilityReport } from './harness-observability.api';
import { summarizeHarnessObservability } from './harness-observability.store';
import type {
  HarnessObservabilityReport,
  HarnessObservabilityReportRequest,
} from './harness-observability.types';

/**
 * Describes the Harness Observability View Props shape used by the Harness observability
 * workflow.
 */
interface HarnessObservabilityViewProps {
  request?: HarnessObservabilityReportRequest;
  report?: HarnessObservabilityReport | null;
  loading?: boolean;
  error?: string | null;
  onBuild?: (
    request: HarnessObservabilityReportRequest,
  ) => Promise<HarnessObservabilityReport> | HarnessObservabilityReport;
}

/**
 * Stores the default Request value used by the Harness observability workflow.
 */
const defaultRequest: HarnessObservabilityReportRequest = {
  output_dir: '',
  trace_path: null,
  include_samples: true,
};

/**
 * Renders or coordinates Harness Observability View for the Harness observability UI flow.
 */
export function HarnessObservabilityView({
  request = defaultRequest,
  report = null,
  loading = false,
  error = null,
  onBuild,
}: HarnessObservabilityViewProps) {
  const [localReport, setLocalReport] = useState<HarnessObservabilityReport | null>(report);
  const [localLoading, setLocalLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const activeReport = report ?? localReport;
  const running = loading || localLoading;
  const view = useMemo(() => summarizeHarnessObservability(activeReport), [activeReport]);

  const buildReport = async () => {
    setLocalLoading(true);
    setLocalError(null);
    try {
      const result = await (onBuild ? onBuild(request) : buildHarnessObservabilityReport(request));
      setLocalReport(result);
    } catch (err: unknown) {
      setLocalError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Harness observability report could not be built.',
          fallbackRecovery: ['Check the trace path and output directory permissions.'],
        }),
      );
    } finally {
      setLocalLoading(false);
    }
  };

  return (
    <aside className="sidebar mode-aside stress-harness-panel" aria-label="Harness observability">
      <div className="ctx-head">
        <div>
          <h3>Stress Harness</h3>
          <div className="ctx-sub">Harness observability</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card" aria-label="Harness observability status">
          <div className="stress-harness-title">
            <Icon name="shield" size={16} />
            <div>
              <strong>{view.title}</strong>
              <span>{view.statusLabel}</span>
            </div>
          </div>
          <button type="button" className="btn-primary" disabled={running} onClick={buildReport}>
            {running ? 'Building...' : 'Build report'}
          </button>
          {(error || localError) && <div className="world-entry-error">{error ?? localError}</div>}
        </section>

        <div className="stress-harness-stats" aria-label="Harness observability summary">
          <HarnessStat label="Events" value={view.eventLabel} />
          <HarnessStat label="Phases" value={view.phaseLabel} />
          <HarnessStat label="Diagnostics" value={view.diagnosticLabel} />
        </div>

        {activeReport && (
          <>
            <section className="stress-harness-card" aria-label="Harness observability outputs">
              <div className="stress-harness-section-head">
                <span>Outputs</span>
                <small>{activeReport.run_id}</small>
              </div>
              <dl className="stress-harness-output-list">
                <div>
                  <dt>Trace</dt>
                  <dd>{activeReport.trace_path ?? 'No trace artifact written'}</dd>
                </div>
                <div>
                  <dt>Report</dt>
                  <dd>{view.reportLabel}</dd>
                </div>
              </dl>
            </section>

            <section className="stress-harness-card" aria-label="Harness observability phases">
              <div className="stress-harness-section-head">
                <span>Trace phases</span>
                <small>{activeReport.phase_counts.length}</small>
              </div>
              <div className="stress-harness-findings">
                {activeReport.phase_counts.map((phase) => (
                  <article key={phase.phase}>
                    <span>{phase.phase}</span>
                    <strong>
                      {phase.count} event{phase.count === 1 ? '' : 's'}
                    </strong>
                  </article>
                ))}
              </div>
            </section>

            {activeReport.diagnostics.length > 0 && (
              <section className="stress-harness-card" aria-label="Harness diagnostics">
                <div className="stress-harness-section-head">
                  <span>Diagnostics</span>
                  <small>{activeReport.diagnostics.length}</small>
                </div>
                <div className="stress-harness-findings">
                  {activeReport.diagnostics.map((diagnostic, index) => (
                    <article key={`${diagnostic.category}-${diagnostic.event_id ?? index}`}>
                      <span>{diagnostic.severity}</span>
                      <strong>{diagnostic.category}</strong>
                      <p>{diagnostic.message}</p>
                      {diagnostic.event_id && <small>{diagnostic.event_id}</small>}
                    </article>
                  ))}
                </div>
              </section>
            )}
          </>
        )}
      </div>
    </aside>
  );
}

/**
 * Renders or coordinates Harness Stat for the Harness observability UI flow.
 */
function HarnessStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="stress-harness-stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
