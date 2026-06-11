/**
 * Renders the Response recovery interface for the ai feature. Components here translate props
 * and store state into author-facing controls.
 */
import { responseRecoverySummary } from './response-recovery.store';
import type { ResponseRecoveryResult } from './response-recovery.types';

/**
 * Describes the Response Recovery View Props shape used by the Response recovery workflow.
 */
interface ResponseRecoveryViewProps {
  result?: ResponseRecoveryResult | null;
}

/**
 * Renders or coordinates Response Recovery View for the Response recovery UI flow.
 */
export function ResponseRecoveryView({ result = null }: ResponseRecoveryViewProps) {
  return (
    <section className="ai-harness-card" aria-label="Response recovery">
      <div>
        <h4>Response recovery</h4>
        <p>{responseRecoverySummary(result)}</p>
      </div>
      <div className="ai-harness-chip-row">
        <span>JSON extraction</span>
        <span>field repair</span>
        <span>safe failure</span>
      </div>
    </section>
  );
}
