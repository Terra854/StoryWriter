// Defines serialized Rust models for Fact. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use super::entry::CanonStatus;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Carries Canon Fact data across the Fact backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CanonFact {
    pub id: Uuid,
    pub subject_id: String,
    pub predicate: String,
    pub object_value: String,
    pub source_file: String,
    pub canon_status: CanonStatus,
    pub timestamp_order: Option<i32>,
}
