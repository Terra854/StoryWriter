/**
 * Renders the Multi pass refinement runs interface for the stress feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useState } from 'react';

import { formatRecoverableError } from '../workspace/error-recovery.store';
import { runMultiPassRefinement } from './multi-pass-refinement-runs.api';
import {
  multiPassRefinementCanRun,
  multiPassRefinementSummary,
} from './multi-pass-refinement-runs.store';
import type {
  MultiPassRefinementRequest,
  MultiPassRefinementResult,
} from './multi-pass-refinement-runs.types';

/**
 * Describes the Multi Pass Refinement View Props shape used by the Multi pass refinement runs
 * workflow.
 */
interface MultiPassRefinementViewProps {
  request?: MultiPassRefinementRequest | null;
  result?: MultiPassRefinementResult | null;
  onRun?: (
    request: MultiPassRefinementRequest,
  ) => Promise<MultiPassRefinementResult> | MultiPassRefinementResult;
}

/**
 * Renders or coordinates Multi Pass Refinement Runs View for the Multi pass refinement runs UI
 * flow.
 */
export function MultiPassRefinementRunsView({
  request = null,
  result = null,
  onRun,
}: MultiPassRefinementViewProps) {
  const [localResult, setLocalResult] = useState<MultiPassRefinementResult | null>(result);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const canRun = !loading && !!request && multiPassRefinementCanRun(request);

  const run = async () => {
    if (!request || !canRun) return;
    setLoading(true);
    setError(null);
    try {
      setLocalResult(await (onRun ? onRun(request) : runMultiPassRefinement(request)));
    } catch (err: unknown) {
      setError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Multi-pass refinement failed.',
        }),
      );
    } finally {
      setLoading(false);
    }
  };

  return (
    <aside
      className="sidebar mode-aside stress-harness-panel"
      aria-label="Multi-pass refinement runs"
    >
      <div className="ctx-head">
        <div>
          <h3>Refinement Runs</h3>
          <div className="ctx-sub">Baseline and adjusted passes</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card">
          <strong>{multiPassRefinementSummary(activeResult)}</strong>
          <button className="btn-primary" type="button" disabled={!canRun} onClick={run}>
            {loading ? 'Refining...' : 'Run refinement'}
          </button>
          {error && <div className="world-entry-error">{error}</div>}
        </section>
        {activeResult && (
          <section className="stress-harness-card">
            <div className="stress-harness-section-head">
              <span>Passes</span>
              <small>{activeResult.report_path}</small>
            </div>
            <div className="stress-harness-findings">
              {activeResult.passes.map((pass) => (
                <article key={pass.run_id}>
                  <span>{pass.route_label}</span>
                  <strong>Pass {pass.pass_number}</strong>
                  <p>
                    score {pass.quality_score.toFixed(1)} · {pass.adjustments_applied.length}{' '}
                    adjustment(s)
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
