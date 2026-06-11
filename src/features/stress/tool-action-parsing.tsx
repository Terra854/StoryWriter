/**
 * Renders the Tool action parsing interface for the stress feature. Components here translate
 * props and store state into author-facing controls.
 */
import { useMemo, useState } from 'react';

import { Icon } from '../../app/storywriter-ui/icons';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { parseToolActions } from './tool-action-parsing.api';
import { summarizeToolActionParsing } from './tool-action-parsing.store';
import type { ToolActionParseRequest, ToolActionParseResult } from './tool-action-parsing.types';

/**
 * Describes the Tool Action Parsing View Props shape used by the Tool action parsing workflow.
 */
interface ToolActionParsingViewProps {
  request?: ToolActionParseRequest;
  result?: ToolActionParseResult | null;
  loading?: boolean;
  error?: string | null;
  onParse?: (
    request: ToolActionParseRequest,
  ) => Promise<ToolActionParseResult> | ToolActionParseResult;
}

/**
 * Stores the default Request value used by the Tool action parsing workflow.
 */
const defaultRequest: ToolActionParseRequest = {
  workflow: 'assistant_chat',
  raw_response:
    '{"workflow":"assistant_chat","status":"success","user_visible_text":"No response loaded.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}',
  include_raw_actions: false,
};

/**
 * Renders or coordinates Tool Action Parsing View for the Tool action parsing UI flow.
 */
export function ToolActionParsingView({
  request = defaultRequest,
  result = null,
  loading = false,
  error = null,
  onParse,
}: ToolActionParsingViewProps) {
  const [localResult, setLocalResult] = useState<ToolActionParseResult | null>(result);
  const [localLoading, setLocalLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const activeResult = result ?? localResult;
  const running = loading || localLoading;
  const view = useMemo(() => summarizeToolActionParsing(activeResult), [activeResult]);

  const parseResponse = async () => {
    setLocalLoading(true);
    setLocalError(null);
    try {
      const parsed = await (onParse ? onParse(request) : parseToolActions(request));
      setLocalResult(parsed);
    } catch (err: unknown) {
      setLocalError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Tool actions could not be parsed.',
          fallbackRecovery: ['Check the workflow contract and structured response envelope.'],
        }),
      );
    } finally {
      setLocalLoading(false);
    }
  };

  return (
    <aside className="sidebar mode-aside stress-harness-panel" aria-label="Tool action parsing">
      <div className="ctx-head">
        <div>
          <h3>Stress Harness</h3>
          <div className="ctx-sub">Tool action parsing</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card" aria-label="Tool action status">
          <div className="stress-harness-title">
            <Icon name="shield" size={16} />
            <div>
              <strong>{view.title}</strong>
              <span>{view.statusLabel}</span>
            </div>
          </div>
          <button type="button" className="btn-primary" disabled={running} onClick={parseResponse}>
            {running ? 'Parsing...' : 'Parse actions'}
          </button>
          {(error || localError) && <div className="world-entry-error">{error ?? localError}</div>}
        </section>

        <div className="stress-harness-stats" aria-label="Tool action summary">
          <HarnessStat label="Actions" value={view.actionLabel} />
          <HarnessStat label="Valid" value={view.validLabel} />
          <HarnessStat label="Review" value={view.reviewLabel} />
        </div>

        {activeResult && (
          <section className="stress-harness-card" aria-label="Parsed tool actions">
            <div className="stress-harness-section-head">
              <span>Parsed actions</span>
              <small>{activeResult.contract_id}</small>
            </div>
            <div className="stress-harness-findings">
              {activeResult.actions.map((action) => (
                <article key={`${action.index}-${action.action_type}`}>
                  <span>{action.status}</span>
                  <strong>{action.action_type || 'Unknown action'}</strong>
                  <p>
                    {action.review_required ? 'Requires review before apply.' : 'Context request.'}
                  </p>
                  <small>
                    source {action.source_action_type || 'missing'} · {action.errors.length} errors
                    · {action.warnings.length} warnings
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
 * Renders or coordinates Harness Stat for the Tool action parsing UI flow.
 */
function HarnessStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="stress-harness-stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
