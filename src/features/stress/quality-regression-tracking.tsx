/**
 * Renders the Quality regression tracking interface for the stress feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useState } from 'react';

import { formatRecoverableError } from '../workspace/error-recovery.store';
import { compareQualityRegression } from './quality-regression-tracking.api';
import {
  qualityRegressionCanRun,
  qualityRegressionSummary,
} from './quality-regression-tracking.store';
import type {
  QualityRegressionTrackingRequest,
  QualityRegressionTrackingResult,
} from './quality-regression-tracking.types';

/**
 * Describes the Quality Regression Tracking View Props shape used by the Quality regression
 * tracking workflow.
 */
interface QualityRegressionTrackingViewProps {
  request?: QualityRegressionTrackingRequest | null;
  result?: QualityRegressionTrackingResult | null;
  onCompare?: (
    request: QualityRegressionTrackingRequest,
  ) => Promise<QualityRegressionTrackingResult> | QualityRegressionTrackingResult;
}

/**
 * Renders or coordinates Quality Regression Tracking View for the Quality regression tracking
 * UI flow.
 */
export function QualityRegressionTrackingView({
  request = null,
  result = null,
  onCompare,
}: QualityRegressionTrackingViewProps) {
  const [localResult, setLocalResult] = useState<QualityRegressionTrackingResult | null>(result);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const canRun = !loading && !!request && qualityRegressionCanRun(request);

  const run = async () => {
    if (!request || !canRun) return;
    setLoading(true);
    setError(null);
    try {
      setLocalResult(await (onCompare ? onCompare(request) : compareQualityRegression(request)));
    } catch (err: unknown) {
      setError(
        formatRecoverableError({ error: err, fallbackMessage: 'Regression comparison failed.' }),
      );
    } finally {
      setLoading(false);
    }
  };

  return (
    <aside
      className="sidebar mode-aside stress-harness-panel"
      aria-label="Quality regression tracking"
    >
      <div className="ctx-head">
        <div>
          <h3>Quality Regression</h3>
          <div className="ctx-sub">Run comparison</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card">
          <strong>{qualityRegressionSummary(activeResult)}</strong>
          <button className="btn-primary" type="button" disabled={!canRun} onClick={run}>
            {loading ? 'Comparing...' : 'Compare runs'}
          </button>
          {error && <div className="world-entry-error">{error}</div>}
        </section>
        {activeResult && (
          <section className="stress-harness-card">
            <div className="stress-harness-section-head">
              <span>Regressions</span>
              <small>{activeResult.report_path ?? 'No report'}</small>
            </div>
            <div className="stress-harness-findings">
              {activeResult.regressions.map((regression) => (
                <article key={`${regression.dimension}-${regression.severity}`}>
                  <span>{regression.severity}</span>
                  <strong>{regression.dimension}</strong>
                  <p>{regression.message}</p>
                </article>
              ))}
            </div>
          </section>
        )}
      </div>
    </aside>
  );
}
