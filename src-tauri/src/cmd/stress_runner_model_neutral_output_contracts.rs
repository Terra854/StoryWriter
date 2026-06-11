// Exposes Stress runner model neutral output contracts operations as Tauri commands. Command
// functions deserialize renderer payloads, delegate to services, and return frontend-safe
// errors.
use crate::models::stress_runner_model_neutral_output_contracts::{
    ModelNeutralOutputContractDetail, ModelNeutralOutputContractListRequest,
    ModelNeutralOutputContractListResult, ModelNeutralOutputContractReport,
    ModelNeutralOutputContractReportRequest, ModelNeutralOutputContractRequest,
};
use crate::services::stress_runner::model_neutral_output_contracts;

/// Handles the list model neutral output contracts Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn list_model_neutral_output_contracts(
    request: ModelNeutralOutputContractListRequest,
) -> ModelNeutralOutputContractListResult {
    model_neutral_output_contracts::list_model_neutral_output_contracts(request)
}

/// Handles the get model neutral output contract Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn get_model_neutral_output_contract(
    request: ModelNeutralOutputContractRequest,
) -> Result<ModelNeutralOutputContractDetail, String> {
    model_neutral_output_contracts::get_model_neutral_output_contract(request)
}

/// Handles the export model neutral output contract report Tauri command by validating inputs
/// and delegating to backend services.
#[tauri::command]
pub fn export_model_neutral_output_contract_report(
    request: ModelNeutralOutputContractReportRequest,
) -> Result<ModelNeutralOutputContractReport, String> {
    model_neutral_output_contracts::export_model_neutral_output_contract_report(request)
}
