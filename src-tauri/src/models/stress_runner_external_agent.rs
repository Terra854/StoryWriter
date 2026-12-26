// Defines serialized Rust models for Stress runner external agent. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::harness_execution::ExecutionMode;
use crate::models::stress_runner_long_form_generation::RunTotals;

use crate::models::stress_runner_long_form_generation::LongFormGenerationScenario;

/// Carries External Agent World Category Seed data across the Stress runner external agent
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ExternalAgentWorldCategorySeed {
    pub name: String,
    #[serde(default)]
    pub plural_name: Option<String>,
    #[serde(default)]
    pub icon_key: String,
    #[serde(default)]
    pub accent_color: String,
}

/// Carries External Agent World Entry Seed data across the Stress runner external agent
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ExternalAgentWorldEntrySeed {
    pub category_name: String,
    pub name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub notes: String,
}

/// Carries External Agent Chapter Seed data across the Stress runner external agent backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ExternalAgentChapterSeed {
    pub title: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub content: String,
}

/// Carries External Agent Story Seed data across the Stress runner external agent backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ExternalAgentStorySeed {
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub logline: String,
    #[serde(default)]
    pub chapters: Vec<ExternalAgentChapterSeed>,
}

/// Carries External Agent Fixture data across the Stress runner external agent backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ExternalAgentFixture {
    #[serde(default)]
    pub world_categories: Vec<ExternalAgentWorldCategorySeed>,
    #[serde(default)]
    pub world_entries: Vec<ExternalAgentWorldEntrySeed>,
    #[serde(default)]
    pub stories: Vec<ExternalAgentStorySeed>,
}

/// Carries External Agent Scenario data across the Stress runner external agent backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ExternalAgentScenario {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub project_name: String,
    #[serde(default)]
    pub fixture: ExternalAgentFixture,
    #[serde(default)]
    pub workflows: Vec<String>,
    #[serde(default)]
    pub long_form_scenario: Option<LongFormGenerationScenario>,
}

/// Carries External Agent Model Profile Input data across the Stress runner external agent
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ExternalAgentModelProfileInput {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub model_name: String,
}

/// Carries External Agent Harness Request data across the Stress runner external agent backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ExternalAgentHarnessRequest {
    #[serde(default)]
    pub scenario_path: Option<String>,
    #[serde(default)]
    pub scenario: Option<ExternalAgentScenario>,
    #[serde(default)]
    pub output_dir: String,
    #[serde(default)]
    pub model_service_address: String,
    #[serde(default)]
    pub model_profile: Option<ExternalAgentModelProfileInput>,
    #[serde(default)]
    pub resume: bool,
    #[serde(default)]
    pub max_chapters: Option<usize>,
    #[serde(default)]
    pub max_words: Option<usize>,
}

/// Carries External Agent Created Artifacts data across the Stress runner external agent
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ExternalAgentCreatedArtifacts {
    pub category_ids: Vec<String>,
    pub entry_ids: Vec<String>,
    pub story_ids: Vec<String>,
    pub document_ids: Vec<String>,
}

/// Carries External Agent Workflow Result data across the Stress runner external agent backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalAgentWorkflowResult {
    pub workflow: String,
    pub status: String,
    #[serde(default)]
    pub artifact_path: Option<String>,
    pub summary: String,
}

/// Carries External Agent Harness Result data across the Stress runner external agent backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExternalAgentHarnessResult {
    /// Legacy reports have no verified mode or accounting schema.
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    #[serde(default, flatten)]
    pub totals: RunTotals,
    pub run_id: String,
    pub status: String,
    pub project_path: String,
    pub trace_path: String,
    pub report_path: String,
    pub created: ExternalAgentCreatedArtifacts,
    pub workflow_results: Vec<ExternalAgentWorkflowResult>,
    pub warnings: Vec<String>,
}
