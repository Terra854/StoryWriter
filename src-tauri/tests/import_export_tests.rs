// Exercises the Import Export backend feature through its command contracts and service tests.
/// Includes service-level tests for Export Project Content.
#[path = "import_export/export-project-content_service.rs"]
mod export_project_content_service;

/// Includes service-level tests for Import Clean Project Content.
#[path = "import_export/import-clean-project-content_service.rs"]
mod import_clean_project_content_service;

/// Includes command-contract tests for Import Export.
#[path = "command_contracts/import_export_contract.rs"]
mod import_export_contract;
