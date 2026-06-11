/**
 * Renders the Long form generation interface for the stress feature. Components here translate
 * props and store state into author-facing controls.
 */
import { useMemo, useState } from 'react';

import { Icon } from '../../app/storywriter-ui/icons';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { runLongFormGenerationHarness } from './long-form-generation.api';
import {
  longFormHarnessCanRun,
  longFormHarnessDisabledReason,
  summarizeLongFormHarnessResult,
} from './long-form-generation.store';
import type {
  LongFormGenerationRequest,
  LongFormGenerationResult,
} from './long-form-generation.types';

/**
 * Describes the Long Form Generation Harness View Props shape used by the Long form generation
 * workflow.
 */
interface LongFormGenerationHarnessViewProps {
  request?: LongFormGenerationRequest | null;
  result?: LongFormGenerationResult | null;
  loading?: boolean;
  error?: string | null;
  onRun?: (
    request: LongFormGenerationRequest,
  ) => Promise<LongFormGenerationResult> | LongFormGenerationResult;
}

/**
 * Renders or coordinates Long Form Generation Harness View for the Long form generation UI
 * flow.
 */
export function LongFormGenerationHarnessView({
  request = null,
  result = null,
  loading = false,
  error = null,
  onRun,
}: LongFormGenerationHarnessViewProps) {
  const [localResult, setLocalResult] = useState<LongFormGenerationResult | null>(result);
  const [localLoading, setLocalLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const running = loading || localLoading;
  const view = useMemo(() => summarizeLongFormHarnessResult(activeResult), [activeResult]);
  const disabledReason = longFormHarnessDisabledReason(request);
  const canRun = !running && !!request && longFormHarnessCanRun(request);

  const runHarness = async () => {
    if (!request || !canRun) return;
    setLocalLoading(true);
    setLocalError(null);
    try {
      const run = await (onRun ? onRun(request) : runLongFormGenerationHarness(request));
      setLocalResult(run);
    } catch (err: unknown) {
      setLocalError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Long-form generation harness failed.',
          fallbackRecovery: [
            'Check the scenario fixture, output directory, and model service address.',
          ],
        }),
      );
    } finally {
      setLocalLoading(false);
    }
  };

  return (
    <aside
      className="sidebar mode-aside stress-harness-panel"
      aria-label="Long-form generation harness"
    >
      <div className="ctx-head">
        <div>
          <h3>Stress Harness</h3>
          <div className="ctx-sub">Long-form generation</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card" aria-label="Long-form harness status">
          <div className="stress-harness-title">
            <Icon name="branch" size={16} />
            <div>
              <strong>{view.title}</strong>
              <span>{view.statusLabel}</span>
            </div>
          </div>
          <button
            type="button"
            className="btn-primary"
            disabled={!canRun}
            onClick={runHarness}
            title={disabledReason ?? undefined}
          >
            {running ? 'Running harness...' : 'Run harness'}
          </button>
          {disabledReason && !running && <p className="stress-harness-muted">{disabledReason}</p>}
          {(error || localError) && <div className="world-entry-error">{error ?? localError}</div>}
        </section>

        <div className="stress-harness-stats" aria-label="Long-form harness summary">
          <HarnessStat label="Artifact" value={view.artifactLabel} />
          <HarnessStat label="Context" value={view.contextLabel} />
          <HarnessStat label="Quality" value={view.qualityLabel} />
          <HarnessStat label="Route" value={view.routeLabel} />
          <HarnessStat label="Phase" value={view.currentPhaseLabel} />
          <HarnessStat label="Elapsed" value={view.elapsedLabel} />
        </div>

        {activeResult && (
          <>
            <section className="stress-harness-card" aria-label="Harness outputs">
              <div className="stress-harness-section-head">
                <span>Outputs</span>
                <small>{activeResult.run_id}</small>
              </div>
              <dl className="stress-harness-output-list">
                <div>
                  <dt>Route</dt>
                  <dd>{activeResult.route_reason ?? view.routeLabel}</dd>
                </div>
                <div>
                  <dt>Safe resume</dt>
                  <dd>{view.safeResumeLabel}</dd>
                </div>
                <div>
                  <dt>Project</dt>
                  <dd>{activeResult.project_path}</dd>
                </div>
                <div>
                  <dt>Trace</dt>
                  <dd>{activeResult.outputs.trace_path}</dd>
                </div>
                <div>
                  <dt>Evaluation</dt>
                  <dd>{activeResult.outputs.evaluation_path}</dd>
                </div>
                <div>
                  <dt>Run report</dt>
                  <dd>{activeResult.outputs.run_report_path}</dd>
                </div>
              </dl>
            </section>
            {(activeResult.phase_trace ?? []).length > 0 && (
              <section className="stress-harness-card" aria-label="Harness phase trace">
                <div className="stress-harness-section-head">
                  <span>Phase trace</span>
                  <small>{activeResult.phase_trace?.length ?? 0}</small>
                </div>
                <div className="stress-harness-findings">
                  {(activeResult.phase_trace ?? []).map((phase) => (
                    <article key={phase.phase_id}>
                      <span>{phase.route_mode}</span>
                      <strong>{phase.phase_label}</strong>
                      <p>{phase.summary}</p>
                      <small>
                        {phase.status} · {Math.round((phase.elapsed_task_ms ?? 0) / 1000)}s task ·{' '}
                        {Math.round((phase.elapsed_overall_ms ?? 0) / 1000)}s total
                      </small>
                    </article>
                  ))}
                </div>
              </section>
            )}
            <section className="stress-harness-card" aria-label="Quality findings">
              <div className="stress-harness-section-head">
                <span>Quality findings</span>
                <small>{activeResult.quality_findings.length}</small>
              </div>
              <div className="stress-harness-findings">
                {activeResult.quality_findings.map((finding) => (
                  <article key={finding.id}>
                    <span>{finding.severity}</span>
                    <strong>{finding.category}</strong>
                    <p>{finding.message}</p>
                  </article>
                ))}
              </div>
            </section>
          </>
        )}
      </div>
    </aside>
  );
}

/**
 * Renders or coordinates Harness Stat for the Long form generation UI flow.
 */
function HarnessStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="stress-harness-stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
