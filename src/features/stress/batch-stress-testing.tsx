/**
 * Renders the Batch stress testing interface for the stress feature. Components here translate
 * props and store state into author-facing controls.
 */
import { useState } from 'react';

import { formatRecoverableError } from '../workspace/error-recovery.store';
import { runBatchStressTesting } from './batch-stress-testing.api';
import { batchStressCanRun, batchStressSummary } from './batch-stress-testing.store';
import type {
  BatchStressTestingRequest,
  BatchStressTestingResult,
} from './batch-stress-testing.types';

/**
 * Describes the Batch Stress Testing View Props shape used by the Batch stress testing
 * workflow.
 */
interface BatchStressTestingViewProps {
  request?: BatchStressTestingRequest | null;
  result?: BatchStressTestingResult | null;
  onRun?: (
    request: BatchStressTestingRequest,
  ) => Promise<BatchStressTestingResult> | BatchStressTestingResult;
}

/**
 * Renders or coordinates Batch Stress Testing View for the Batch stress testing UI flow.
 */
export function BatchStressTestingView({
  request = null,
  result = null,
  onRun,
}: BatchStressTestingViewProps) {
  const [localResult, setLocalResult] = useState<BatchStressTestingResult | null>(result);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const canRun = !loading && !!request && batchStressCanRun(request);

  const run = async () => {
    if (!request || !canRun) return;
    setLoading(true);
    setError(null);
    try {
      setLocalResult(await (onRun ? onRun(request) : runBatchStressTesting(request)));
    } catch (err: unknown) {
      setError(formatRecoverableError({ error: err, fallbackMessage: 'Batch stress run failed.' }));
    } finally {
      setLoading(false);
    }
  };

  return (
    <aside className="sidebar mode-aside stress-harness-panel" aria-label="Batch stress testing">
      <div className="ctx-head">
        <div>
          <h3>Batch Stress</h3>
          <div className="ctx-sub">Scenario matrix</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card">
          <strong>{batchStressSummary(activeResult)}</strong>
          <button className="btn-primary" type="button" disabled={!canRun} onClick={run}>
            {loading ? 'Running batch...' : 'Run batch'}
          </button>
          {error && <div className="world-entry-error">{error}</div>}
        </section>
        {activeResult && (
          <section className="stress-harness-card">
            <div className="stress-harness-section-head">
              <span>Runs</span>
              <small>{activeResult.report_path}</small>
            </div>
            <div className="stress-harness-findings">
              {activeResult.runs.map((run) => (
                <article key={run.run_id}>
                  <span>{run.context_mode}</span>
                  <strong>{run.scenario_id}</strong>
                  <p>
                    {run.model_profile} · score {run.quality_score.toFixed(1)}
                  </p>
                </article>
              ))}
            </div>
          </section>
        )}
      </div>
    </aside>
  );
}
