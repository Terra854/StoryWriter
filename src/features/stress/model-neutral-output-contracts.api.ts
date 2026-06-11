/**
 * Wraps Tauri command calls for Model neutral output contracts. Keeping backend invocations
 * here makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ModelNeutralOutputContractDetail,
  ModelNeutralOutputContractListRequest,
  ModelNeutralOutputContractListResult,
  ModelNeutralOutputContractReport,
  ModelNeutralOutputContractReportRequest,
  ModelNeutralOutputContractRequest,
} from './model-neutral-output-contracts.types';

/**
 * Performs the list Model Neutral Output Contracts operation used by the Model neutral output
 * contracts workflow.
 */
export function listModelNeutralOutputContracts(
  request: ModelNeutralOutputContractListRequest = {},
): Promise<ModelNeutralOutputContractListResult> {
  return invokeCommand<ModelNeutralOutputContractListResult>(
    'list_model_neutral_output_contracts',
    {
      request,
    },
  );
}

/**
 * Performs the get Model Neutral Output Contract operation used by the Model neutral output
 * contracts workflow.
 */
export function getModelNeutralOutputContract(
  request: ModelNeutralOutputContractRequest,
): Promise<ModelNeutralOutputContractDetail> {
  return invokeCommand<ModelNeutralOutputContractDetail>('get_model_neutral_output_contract', {
    request,
  });
}

/**
 * Performs the export Model Neutral Output Contract Report operation used by the Model neutral
 * output contracts workflow.
 */
export function exportModelNeutralOutputContractReport(
  request: ModelNeutralOutputContractReportRequest,
): Promise<ModelNeutralOutputContractReport> {
  return invokeCommand<ModelNeutralOutputContractReport>(
    'export_model_neutral_output_contract_report',
    { request },
  );
}
