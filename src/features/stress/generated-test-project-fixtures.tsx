/**
 * Renders the Generated test project fixtures interface for the stress feature. Components
 * here translate props and store state into author-facing controls.
 */
import { useMemo, useState } from 'react';

import { Icon } from '../../app/storywriter-ui/icons';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { generateTestProjectFixture } from './generated-test-project-fixtures.api';
import {
  generatedFixtureCanRun,
  generatedFixtureDisabledReason,
  summarizeGeneratedFixture,
} from './generated-test-project-fixtures.store';
import type {
  GeneratedTestProjectFixtureRequest,
  GeneratedTestProjectFixtureResult,
} from './generated-test-project-fixtures.types';

/**
 * Describes the Generated Test Project Fixtures View Props shape used by the Generated test
 * project fixtures workflow.
 */
interface GeneratedTestProjectFixturesViewProps {
  request?: GeneratedTestProjectFixtureRequest | null;
  result?: GeneratedTestProjectFixtureResult | null;
  loading?: boolean;
  error?: string | null;
  onGenerate?: (
    request: GeneratedTestProjectFixtureRequest,
  ) => Promise<GeneratedTestProjectFixtureResult> | GeneratedTestProjectFixtureResult;
}

/**
 * Renders or coordinates Generated Test Project Fixtures View for the Generated test project
 * fixtures UI flow.
 */
export function GeneratedTestProjectFixturesView({
  request = null,
  result = null,
  loading = false,
  error = null,
  onGenerate,
}: GeneratedTestProjectFixturesViewProps) {
  const [localResult, setLocalResult] = useState<GeneratedTestProjectFixtureResult | null>(result);
  const [localLoading, setLocalLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const running = loading || localLoading;
  const view = useMemo(() => summarizeGeneratedFixture(activeResult), [activeResult]);
  const disabledReason = generatedFixtureDisabledReason(request);
  const canRun = !running && !!request && generatedFixtureCanRun(request);

  const run = async () => {
    if (!request || !canRun) return;
    setLocalLoading(true);
    setLocalError(null);
    try {
      const generated = await (onGenerate
        ? onGenerate(request)
        : generateTestProjectFixture(request));
      setLocalResult(generated);
    } catch (err: unknown) {
      setLocalError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Generated fixture creation failed.',
          fallbackRecovery: ['Check the scenario and output directory.'],
        }),
      );
    } finally {
      setLocalLoading(false);
    }
  };

  return (
    <aside
      className="sidebar mode-aside stress-harness-panel"
      aria-label="Generated test project fixtures"
    >
      <div className="ctx-head">
        <div>
          <h3>Fixture Projects</h3>
          <div className="ctx-sub">Synthetic stress inputs</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card">
          <div className="stress-harness-title">
            <Icon name="files" size={16} />
            <div>
              <strong>{view.statusLabel}</strong>
              <span>{view.contentLabel}</span>
            </div>
          </div>
          <button
            type="button"
            className="btn-primary"
            disabled={!canRun}
            onClick={run}
            title={disabledReason ?? undefined}
          >
            {running ? 'Generating fixture...' : 'Generate fixture'}
          </button>
          {disabledReason && !running && <p className="stress-harness-muted">{disabledReason}</p>}
          {(error || localError) && <div className="world-entry-error">{error ?? localError}</div>}
        </section>
        <section className="stress-harness-card">
          <div className="stress-harness-section-head">
            <span>Output</span>
          </div>
          <dl className="stress-harness-output-list">
            <div>
              <dt>Project</dt>
              <dd>{view.projectLabel}</dd>
            </div>
            <div>
              <dt>Report</dt>
              <dd>{view.reportLabel}</dd>
            </div>
          </dl>
        </section>
      </div>
    </aside>
  );
}
