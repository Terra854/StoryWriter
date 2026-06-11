/**
 * Renders the Context combination testing interface for the stress feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useState } from 'react';

import { formatRecoverableError } from '../workspace/error-recovery.store';
import { runContextCombinationTesting } from './context-combination-testing.api';
import {
  contextCombinationCanRun,
  contextCombinationSummary,
} from './context-combination-testing.store';
import type {
  ContextCombinationTestingRequest,
  ContextCombinationTestingResult,
} from './context-combination-testing.types';

/**
 * Describes the Context Combination Testing View Props shape used by the Context combination
 * testing workflow.
 */
interface ContextCombinationTestingViewProps {
  request?: ContextCombinationTestingRequest | null;
  result?: ContextCombinationTestingResult | null;
  onRun?: (
    request: ContextCombinationTestingRequest,
  ) => Promise<ContextCombinationTestingResult> | ContextCombinationTestingResult;
}

/**
 * Renders or coordinates Context Combination Testing View for the Context combination testing
 * UI flow.
 */
export function ContextCombinationTestingView({
  request = null,
  result = null,
  onRun,
}: ContextCombinationTestingViewProps) {
  const [localResult, setLocalResult] = useState<ContextCombinationTestingResult | null>(result);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const canRun = !loading && !!request && contextCombinationCanRun(request);

  const run = async () => {
    if (!request || !canRun) return;
    setLoading(true);
    setError(null);
    try {
      setLocalResult(await (onRun ? onRun(request) : runContextCombinationTesting(request)));
    } catch (err: unknown) {
      setError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Context combination testing failed.',
        }),
      );
    } finally {
      setLoading(false);
    }
  };

  return (
    <aside
      className="sidebar mode-aside stress-harness-panel"
      aria-label="Context combination testing"
    >
      <div className="ctx-head">
        <div>
          <h3>Context Combinations</h3>
          <div className="ctx-sub">Compare context sets</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card">
          <strong>{contextCombinationSummary(activeResult)}</strong>
          <button className="btn-primary" type="button" disabled={!canRun} onClick={run}>
            {loading ? 'Comparing...' : 'Compare context'}
          </button>
          {error && <div className="world-entry-error">{error}</div>}
        </section>
        {activeResult && (
          <section className="stress-harness-card">
            <div className="stress-harness-section-head">
              <span>Combination Runs</span>
              <small>{activeResult.report_path}</small>
            </div>
            <div className="stress-harness-findings">
              {activeResult.runs.map((run) => (
                <article key={run.run_id}>
                  <span>{run.context_mode}</span>
                  <strong>{run.combination_name}</strong>
                  <p>
                    score {run.quality_score.toFixed(1)} · {run.word_count} words ·{' '}
                    {run.continuity_issues_open} continuity issue(s)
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
