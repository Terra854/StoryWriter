/**
 * Renders the Long run interruption and resume interface for the stress feature. Components
 * here translate props and store state into author-facing controls.
 */
import { useState } from 'react';

import { formatRecoverableError } from '../workspace/error-recovery.store';
import { resumeLongRun } from './long-run-interruption-and-resume.api';
import {
  longRunResumeCanRun,
  longRunResumeSummary,
} from './long-run-interruption-and-resume.store';
import type {
  LongRunResumeRequest,
  LongRunResumeResult,
} from './long-run-interruption-and-resume.types';

/**
 * Describes the Long Run Resume View Props shape used by the Long run interruption and resume
 * workflow.
 */
interface LongRunResumeViewProps {
  request?: LongRunResumeRequest | null;
  result?: LongRunResumeResult | null;
  onResume?: (request: LongRunResumeRequest) => Promise<LongRunResumeResult> | LongRunResumeResult;
}

/**
 * Renders or coordinates Long Run Resume View for the Long run interruption and resume UI
 * flow.
 */
export function LongRunResumeView({
  request = null,
  result = null,
  onResume,
}: LongRunResumeViewProps) {
  const [localResult, setLocalResult] = useState<LongRunResumeResult | null>(result);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const canRun = !loading && !!request && longRunResumeCanRun(request);

  const run = async () => {
    if (!request || !canRun) return;
    setLoading(true);
    setError(null);
    try {
      setLocalResult(await (onResume ? onResume(request) : resumeLongRun(request)));
    } catch (err: unknown) {
      setError(formatRecoverableError({ error: err, fallbackMessage: 'Resume failed.' }));
    } finally {
      setLoading(false);
    }
  };

  return (
    <aside className="sidebar mode-aside stress-harness-panel" aria-label="Long-run resume">
      <div className="ctx-head">
        <div>
          <h3>Resume Run</h3>
          <div className="ctx-sub">Durable stress checkpoint</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card">
          <strong>{longRunResumeSummary(activeResult)}</strong>
          <button className="btn-primary" type="button" disabled={!canRun} onClick={run}>
            {loading ? 'Resuming...' : 'Resume run'}
          </button>
          {error && <div className="world-entry-error">{error}</div>}
        </section>
        {activeResult && (
          <section className="stress-harness-card">
            <div className="stress-harness-section-head">
              <span>Checkpoint</span>
              <small>{activeResult.run_id}</small>
            </div>
            <p className="stress-harness-muted">{activeResult.run_report_path}</p>
          </section>
        )}
      </div>
    </aside>
  );
}
