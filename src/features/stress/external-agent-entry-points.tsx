/**
 * Renders the External agent entry points interface for the stress feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useMemo, useState } from 'react';

import { Icon } from '../../app/storywriter-ui/icons';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { runExternalAgentHarness } from './external-agent-entry-points.api';
import {
  externalAgentHarnessCanRun,
  externalAgentHarnessDisabledReason,
  summarizeExternalAgentHarnessResult,
} from './external-agent-entry-points.store';
import type {
  ExternalAgentHarnessRequest,
  ExternalAgentHarnessResult,
} from './external-agent-entry-points.types';

/**
 * Describes the External Agent Harness View Props shape used by the External agent entry
 * points workflow.
 */
interface ExternalAgentHarnessViewProps {
  request?: ExternalAgentHarnessRequest | null;
  result?: ExternalAgentHarnessResult | null;
  loading?: boolean;
  error?: string | null;
  onRun?: (
    request: ExternalAgentHarnessRequest,
  ) => Promise<ExternalAgentHarnessResult> | ExternalAgentHarnessResult;
}

/**
 * Renders or coordinates External Agent Harness View for the External agent entry points UI
 * flow.
 */
export function ExternalAgentHarnessView({
  request = null,
  result = null,
  loading = false,
  error = null,
  onRun,
}: ExternalAgentHarnessViewProps) {
  const [localResult, setLocalResult] = useState<ExternalAgentHarnessResult | null>(result);
  const [localLoading, setLocalLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const running = loading || localLoading;
  const view = useMemo(() => summarizeExternalAgentHarnessResult(activeResult), [activeResult]);
  const disabledReason = externalAgentHarnessDisabledReason(request);
  const canRun = !running && !!request && externalAgentHarnessCanRun(request);

  const runHarness = async () => {
    if (!request || !canRun) return;
    setLocalLoading(true);
    setLocalError(null);
    try {
      const run = await (onRun ? onRun(request) : runExternalAgentHarness(request));
      setLocalResult(run);
    } catch (err: unknown) {
      setLocalError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'External agent harness failed.',
          fallbackRecovery: ['Check the scenario fixture, output directory, and model endpoint.'],
        }),
      );
    } finally {
      setLocalLoading(false);
    }
  };

  return (
    <aside className="sidebar mode-aside stress-harness-panel" aria-label="External agent harness">
      <div className="ctx-head">
        <div>
          <h3>Stress Harness</h3>
          <div className="ctx-sub">External agent entry points</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card" aria-label="External agent harness status">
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

        <div className="stress-harness-stats" aria-label="External agent harness summary">
          <HarnessStat label="Project" value={view.projectLabel} />
          <HarnessStat label="Workflows" value={view.workflowLabel} />
          <HarnessStat label="Report" value={view.reportLabel} />
        </div>

        {activeResult && (
          <section className="stress-harness-card" aria-label="External agent workflow results">
            <div className="stress-harness-section-head">
              <span>Workflow results</span>
              <small>{activeResult.run_id}</small>
            </div>
            <div className="stress-harness-findings">
              {activeResult.workflow_results.map((workflow) => (
                <article key={workflow.workflow}>
                  <span>{workflow.status}</span>
                  <strong>{workflow.workflow}</strong>
                  <p>{workflow.summary}</p>
                  {workflow.artifact_path && <small>{workflow.artifact_path}</small>}
                </article>
              ))}
            </div>
          </section>
        )}
      </div>
    </aside>
  );
}

/**
 * Renders or coordinates Harness Stat for the External agent entry points UI flow.
 */
function HarnessStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="stress-harness-stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
