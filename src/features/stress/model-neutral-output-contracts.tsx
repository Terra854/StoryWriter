/**
 * Renders the Model neutral output contracts interface for the stress feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useMemo, useState } from 'react';

import { Icon } from '../../app/storywriter-ui/icons';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { listModelNeutralOutputContracts } from './model-neutral-output-contracts.api';
import { summarizeModelNeutralOutputContracts } from './model-neutral-output-contracts.store';
import type {
  ModelNeutralOutputContractListRequest,
  ModelNeutralOutputContractListResult,
  ModelNeutralOutputContractSummary,
} from './model-neutral-output-contracts.types';

/**
 * Describes the Model Neutral Output Contracts View Props shape used by the Model neutral
 * output contracts workflow.
 */
interface ModelNeutralOutputContractsViewProps {
  request?: ModelNeutralOutputContractListRequest;
  contracts?: ModelNeutralOutputContractSummary[];
  loading?: boolean;
  error?: string | null;
  onLoad?: (
    request: ModelNeutralOutputContractListRequest,
  ) => Promise<ModelNeutralOutputContractListResult> | ModelNeutralOutputContractListResult;
}

/**
 * Renders or coordinates Model Neutral Output Contracts View for the Model neutral output
 * contracts UI flow.
 */
export function ModelNeutralOutputContractsView({
  request = {},
  contracts = [],
  loading = false,
  error = null,
  onLoad,
}: ModelNeutralOutputContractsViewProps) {
  const [localContracts, setLocalContracts] =
    useState<ModelNeutralOutputContractSummary[]>(contracts);
  const [localLoading, setLocalLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const activeContracts = contracts.length > 0 ? contracts : localContracts;
  const running = loading || localLoading;
  const view = useMemo(
    () => summarizeModelNeutralOutputContracts(activeContracts),
    [activeContracts],
  );

  const loadContracts = async () => {
    setLocalLoading(true);
    setLocalError(null);
    try {
      const result = await (onLoad ? onLoad(request) : listModelNeutralOutputContracts(request));
      setLocalContracts(result.contracts);
    } catch (err: unknown) {
      setLocalError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Output contracts could not be loaded.',
          fallbackRecovery: ['Check structured response contracts and prompt template metadata.'],
        }),
      );
    } finally {
      setLocalLoading(false);
    }
  };

  return (
    <aside className="sidebar mode-aside stress-harness-panel" aria-label="Output contracts">
      <div className="ctx-head">
        <div>
          <h3>Stress Harness</h3>
          <div className="ctx-sub">Model-neutral output contracts</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card" aria-label="Output contract status">
          <div className="stress-harness-title">
            <Icon name="shield" size={16} />
            <div>
              <strong>{view.title}</strong>
              <span>{view.statusLabel}</span>
            </div>
          </div>
          <button type="button" className="btn-primary" disabled={running} onClick={loadContracts}>
            {running ? 'Loading...' : 'Load contracts'}
          </button>
          {(error || localError) && <div className="world-entry-error">{error ?? localError}</div>}
        </section>

        <div className="stress-harness-stats" aria-label="Output contract summary">
          <HarnessStat label="Contracts" value={view.contractLabel} />
          <HarnessStat label="Workflows" value={view.workflowLabel} />
          <HarnessStat label="Examples" value={view.interpretationLabel} />
        </div>

        {activeContracts.length > 0 && (
          <section className="stress-harness-card" aria-label="Model-neutral contracts">
            <div className="stress-harness-section-head">
              <span>Contracts</span>
              <small>{activeContracts.length}</small>
            </div>
            <div className="stress-harness-findings">
              {activeContracts.map((contract) => (
                <article key={contract.id}>
                  <span>{contract.workflow}</span>
                  <strong>{contract.title}</strong>
                  <p>{contract.recovery_strategy}</p>
                  <small>
                    {contract.response_modes.join(' · ')} · {contract.prompt_template_ids.length}{' '}
                    prompt
                    {contract.prompt_template_ids.length === 1 ? '' : 's'}
                  </small>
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
 * Renders or coordinates Harness Stat for the Model neutral output contracts UI flow.
 */
function HarnessStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="stress-harness-stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
