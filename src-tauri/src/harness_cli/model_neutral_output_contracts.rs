// Defines Rust backend wiring for Model neutral output contracts.
use crate::models::stress_runner_model_neutral_output_contracts::{
    ModelNeutralOutputContractReport, ModelNeutralOutputContractReportRequest,
};
use crate::services::stress_runner::model_neutral_output_contracts;

/// Implements the export model neutral output contract report cli operation for Model neutral
/// output contracts.
pub fn export_model_neutral_output_contract_report_cli(
    request: ModelNeutralOutputContractReportRequest,
) -> Result<ModelNeutralOutputContractReport, String> {
    model_neutral_output_contracts::export_model_neutral_output_contract_report(request)
}
