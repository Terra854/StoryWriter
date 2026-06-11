// Exercises the Stress Batch backend feature through its command contracts and service tests.
/// Includes command-contract tests for Generated Test Project Fixtures.
#[path = "command_contracts/generated-test-project-fixtures_contract.rs"]
mod generated_test_project_fixtures_contract;

/// Includes command-contract tests for Batch Stress Testing.
#[path = "command_contracts/batch-stress-testing_contract.rs"]
mod batch_stress_testing_contract;

/// Includes command-contract tests for Long Run Interruption And Resume.
#[path = "command_contracts/long-run-interruption-and-resume_contract.rs"]
mod long_run_interruption_and_resume_contract;

/// Includes command-contract tests for Quality Regression Tracking.
#[path = "command_contracts/quality-regression-tracking_contract.rs"]
mod quality_regression_tracking_contract;

/// Includes fixture helpers for Generated Test Project Fixtures.
#[path = "stress_runner/generated-test-project-fixtures_service.rs"]
mod generated_test_project_fixtures_service;

/// Includes CLI entrypoint tests for Generated Test Project Fixtures.
#[path = "stress_runner/generated-test-project-fixtures_cli.rs"]
mod generated_test_project_fixtures_cli;

/// Includes service-level tests for Batch Stress Testing.
#[path = "stress_runner/batch-stress-testing_service.rs"]
mod batch_stress_testing_service;

/// Includes CLI entrypoint tests for Batch Stress Testing.
#[path = "stress_runner/batch-stress-testing_cli.rs"]
mod batch_stress_testing_cli;

/// Includes service-level tests for Long Run Interruption And Resume.
#[path = "stress_runner/long-run-interruption-and-resume_service.rs"]
mod long_run_interruption_and_resume_service;

/// Includes CLI entrypoint tests for Long Run Interruption And Resume.
#[path = "stress_runner/long-run-interruption-and-resume_cli.rs"]
mod long_run_interruption_and_resume_cli;

/// Includes service-level tests for Quality Regression Tracking.
#[path = "stress_runner/quality-regression-tracking_service.rs"]
mod quality_regression_tracking_service;

/// Includes CLI entrypoint tests for Quality Regression Tracking.
#[path = "stress_runner/quality-regression-tracking_cli.rs"]
mod quality_regression_tracking_cli;
