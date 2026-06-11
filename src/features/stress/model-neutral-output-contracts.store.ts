/**
 * Owns client-side state transitions for Model neutral output contracts. Views use this store
 * so loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  ModelNeutralOutputContractDetail,
  ModelNeutralOutputContractReport,
  ModelNeutralOutputContractSummary,
  ModelNeutralOutputContractsViewModel,
} from './model-neutral-output-contracts.types';

/**
 * Performs the summarize Model Neutral Output Contracts operation used by the Model neutral
 * output contracts workflow.
 */
export function summarizeModelNeutralOutputContracts(
  contracts: ModelNeutralOutputContractSummary[],
  report: ModelNeutralOutputContractReport | null = null,
): ModelNeutralOutputContractsViewModel {
  const workflows = new Set(contracts.map((contract) => contract.workflow));
  const interpretations = report?.interpretations.length ?? 0;
  return {
    title: 'Output contracts',
    statusLabel: report ? report.status : 'Loaded from structured response registry',
    contractLabel: `${contracts.length} contract${contracts.length === 1 ? '' : 's'}`,
    workflowLabel: `${workflows.size} workflow${workflows.size === 1 ? '' : 's'}`,
    interpretationLabel: `${interpretations} interpretation${interpretations === 1 ? '' : 's'}`,
    reportLabel: report?.report_path ?? 'No report written',
  };
}

/**
 * Performs the contract Covers Workflow operation used by the Model neutral output contracts
 * workflow.
 */
export function contractCoversWorkflow(
  contracts: ModelNeutralOutputContractSummary[],
  workflow: string,
): boolean {
  return contracts.some((contract) => contract.workflow === workflow);
}

/**
 * Performs the contract Has Prompt Coverage operation used by the Model neutral output
 * contracts workflow.
 */
export function contractHasPromptCoverage(contract: ModelNeutralOutputContractSummary): boolean {
  return contract.prompt_template_ids.length > 0;
}

/**
 * Describes the Model Neutral Output Contracts Store shape used by the Model neutral output
 * contracts workflow.
 */
interface ModelNeutralOutputContractsStore {
  loading: boolean;
  contracts: ModelNeutralOutputContractSummary[];
  selected: ModelNeutralOutputContractDetail | null;
  report: ModelNeutralOutputContractReport | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setContracts: (contracts: ModelNeutralOutputContractSummary[]) => void;
  setSelected: (selected: ModelNeutralOutputContractDetail | null) => void;
  setReport: (report: ModelNeutralOutputContractReport | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Model neutral output contracts workflow.
 */
export const useModelNeutralOutputContractsStore = create<ModelNeutralOutputContractsStore>(
  (set) => ({
    loading: false,
    contracts: [],
    selected: null,
    report: null,
    error: null,
    setLoading: (loading) => set({ loading }),
    setContracts: (contracts) => set({ contracts, error: null }),
    setSelected: (selected) => set({ selected, error: null }),
    setReport: (report) => set({ report, error: null }),
    setError: (error) => set({ error }),
  }),
);
