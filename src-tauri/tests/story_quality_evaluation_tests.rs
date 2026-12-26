// Exercises the Story Quality Evaluation backend feature through its command contracts and service tests.
/// Includes command-contract tests for Story Quality Evaluation.
#[path = "command_contracts/story-quality-evaluation_contract.rs"]
mod story_quality_evaluation_contract;

/// Includes service-level tests for Story Quality Evaluation.
#[path = "stress_runner/story-quality-evaluation_service.rs"]
mod story_quality_evaluation_service;

/// Includes CLI entrypoint tests for Story Quality Evaluation.
#[path = "stress_runner/story-quality-evaluation_cli.rs"]
mod story_quality_evaluation_cli;

/// Exercises withheld evidence counts, sealed ballots and redacted reviewer packets.
#[path = "stress_runner/blind_reviews.rs"]
mod blind_reviews;
