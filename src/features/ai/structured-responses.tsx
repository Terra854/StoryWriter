/**
 * Renders the Structured responses interface for the ai feature. Components here translate
 * props and store state into author-facing controls.
 */
import {
  BUILT_IN_STRUCTURED_RESPONSE_CONTRACTS,
  structuredResponseSummary,
} from './structured-responses.store';
import type { StructuredResponseContract } from './structured-responses.types';

/**
 * Describes the Structured Responses View Props shape used by the Structured responses
 * workflow.
 */
interface StructuredResponsesViewProps {
  contracts?: StructuredResponseContract[];
}

/**
 * Renders or coordinates Structured Responses View for the Structured responses UI flow.
 */
export function StructuredResponsesView({
  contracts = BUILT_IN_STRUCTURED_RESPONSE_CONTRACTS,
}: StructuredResponsesViewProps) {
  return (
    <section className="ai-harness-card" aria-label="Structured responses">
      <div>
        <h4>Structured responses</h4>
        <p>{structuredResponseSummary(contracts)}</p>
      </div>
      <div className="ai-harness-chip-row">
        <span>prose</span>
        <span>actions</span>
        <span>metadata</span>
        <span>warnings</span>
        <span>errors</span>
      </div>
    </section>
  );
}
