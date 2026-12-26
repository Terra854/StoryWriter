//! Persistent diagnostic records. These versions do not affect the project file format.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// An address alone never enables inference.
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    #[default]
    Synthetic,
    Replay,
    Live,
}

/// Absence of provider measurements must survive serialization.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TokenUsage {
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
}

/// A model finish is provisional until the workflow validates the result.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AttemptOutcome {
    Complete,
    Truncated,
    Interrupted,
    Unknown,
    Refused,
    Failed,
    Cancelled,
}

/// A retry consumes a new ordinal, while retaining the original task identity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AttemptRecord {
    pub ordinal: u32,
    pub trigger: String,
    pub elapsed_ms: u64,
    pub outcome: AttemptOutcome,
    pub usage: TokenUsage,
}

/// One denominator entry regardless of how many attempts it takes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskRecord {
    pub task_id: String,
    pub phase: String,
    pub section_id: Option<String>,
    pub attempts: Vec<AttemptRecord>,
    pub validated: bool,
}

/// Metadata only. Store scenario outputs separately from execution evidence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunRecord {
    pub schema_version: u32,
    pub run_id: Uuid,
    pub mode: ExecutionMode,
    pub tasks: Vec<TaskRecord>,
    pub usage: TokenUsage,
}
impl RunRecord {
    /// Allocate an isolated run without assuming work or usage.
    pub fn new(mode: ExecutionMode) -> Self {
        Self {
            schema_version: 1,
            run_id: Uuid::new_v4(),
            mode,
            tasks: vec![],
            usage: TokenUsage::default(),
        }
    }
}
