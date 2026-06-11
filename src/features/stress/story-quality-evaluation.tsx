/**
 * Renders the Story quality evaluation interface for the stress feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useMemo, useState } from 'react';

import { Icon } from '../../app/storywriter-ui/icons';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { evaluateStoryQuality } from './story-quality-evaluation.api';
import {
  storyQualityCanRun,
  storyQualityDisabledReason,
  summarizeStoryQualityResult,
} from './story-quality-evaluation.store';
import type {
  StoryQualityEvaluationRequest,
  StoryQualityEvaluationResult,
} from './story-quality-evaluation.types';

/**
 * Describes the Story Quality Evaluation View Props shape used by the Story quality evaluation
 * workflow.
 */
interface StoryQualityEvaluationViewProps {
  request?: StoryQualityEvaluationRequest | null;
  result?: StoryQualityEvaluationResult | null;
  loading?: boolean;
  error?: string | null;
  onRun?: (
    request: StoryQualityEvaluationRequest,
  ) => Promise<StoryQualityEvaluationResult> | StoryQualityEvaluationResult;
}

/**
 * Renders or coordinates Story Quality Evaluation View for the Story quality evaluation UI
 * flow.
 */
export function StoryQualityEvaluationView({
  request = null,
  result = null,
  loading = false,
  error = null,
  onRun,
}: StoryQualityEvaluationViewProps) {
  const [localResult, setLocalResult] = useState<StoryQualityEvaluationResult | null>(result);
  const [localLoading, setLocalLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const running = loading || localLoading;
  const view = useMemo(() => summarizeStoryQualityResult(activeResult), [activeResult]);
  const disabledReason = storyQualityDisabledReason(request);
  const canRun = !running && !!request && storyQualityCanRun(request);

  const runEvaluation = async () => {
    if (!request || !canRun) return;
    setLocalLoading(true);
    setLocalError(null);
    try {
      const evaluation = await (onRun ? onRun(request) : evaluateStoryQuality(request));
      setLocalResult(evaluation);
    } catch (err: unknown) {
      setLocalError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Story quality evaluation failed.',
          fallbackRecovery: ['Check the document list and output directory.'],
        }),
      );
    } finally {
      setLocalLoading(false);
    }
  };

  return (
    <aside
      className="sidebar mode-aside stress-harness-panel"
      aria-label="Story quality evaluation"
    >
      <div className="ctx-head">
        <div>
          <h3>Stress Harness</h3>
          <div className="ctx-sub">Story quality evaluation</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card" aria-label="Story quality status">
          <div className="stress-harness-title">
            <Icon name="sparkles" size={16} />
            <div>
              <strong>{view.title}</strong>
              <span>{view.statusLabel}</span>
            </div>
          </div>
          <button
            type="button"
            className="btn-primary"
            disabled={!canRun}
            onClick={runEvaluation}
            title={disabledReason ?? undefined}
          >
            {running ? 'Evaluating...' : 'Run evaluation'}
          </button>
          {disabledReason && !running && <p className="stress-harness-muted">{disabledReason}</p>}
          {(error || localError) && <div className="world-entry-error">{error ?? localError}</div>}
        </section>

        <div className="stress-harness-stats" aria-label="Story quality summary">
          <HarnessStat label="Score" value={view.scoreLabel} />
          <HarnessStat label="Findings" value={view.findingsLabel} />
          <HarnessStat label="Report" value={view.reportLabel} />
          <HarnessStat label="Route" value={view.routeLabel} />
          <HarnessStat label="Phase" value={view.currentPhaseLabel} />
          <HarnessStat label="Elapsed" value={view.elapsedLabel} />
        </div>

        {activeResult && (
          <>
            <section className="stress-harness-card" aria-label="Story quality route">
              <div className="stress-harness-section-head">
                <span>Route</span>
                <small>{activeResult.route_mode ?? 'direct'}</small>
              </div>
              <p className="stress-harness-muted">{activeResult.route_reason ?? view.routeLabel}</p>
              <p className="stress-harness-muted">Safe resume: {view.safeResumeLabel}</p>
            </section>
            {(activeResult.phase_trace ?? []).length > 0 && (
              <section className="stress-harness-card" aria-label="Story quality phase trace">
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
            <section className="stress-harness-card" aria-label="Story quality findings">
              <div className="stress-harness-section-head">
                <span>Findings</span>
                <small>{activeResult.findings.length}</small>
              </div>
              <div className="stress-harness-findings">
                {activeResult.findings.map((finding) => (
                  <article key={finding.id}>
                    <span>{finding.severity}</span>
                    <strong>{finding.dimension}</strong>
                    <p>{finding.message}</p>
                    <small>{finding.suggested_improvement}</small>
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
 * Renders or coordinates Harness Stat for the Story quality evaluation UI flow.
 */
function HarnessStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="stress-harness-stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
