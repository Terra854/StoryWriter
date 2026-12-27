// Defines serialized Rust models for Import export. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project_workspace::ProjectWorkspace;

/// Carries Import Batch data across the Import export backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportBatch {
    pub id: String,
    pub source_paths: Vec<String>,
    pub status: String,
}

/// Carries Export Package data across the Import export backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExportPackage {
    pub id: String,
    pub target_path: String,
    pub included_ids: Vec<String>,
    pub status: String,
}

/// Carries Import Export Notice data across the Import export backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportExportNotice {
    pub path: Option<String>,
    pub item_id: Option<String>,
    pub reason: String,
}

/// Carries Exported File data across the Import export backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExportedFile {
    pub item_id: String,
    pub kind: String,
    pub title: String,
    pub path: String,
}

/// Carries Imported Item data across the Import export backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportedItem {
    pub item_id: String,
    pub kind: String,
    pub title: String,
    pub source_path: String,
}

/// Carries Export Project Content Request data across the Import export backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExportProjectContentRequest {
    pub project_path: String,
    pub target_path: String,
    #[serde(default = "default_true")]
    pub include_manuscripts: bool,
    /// Sharing private world notes always requires explicit consent.
    #[serde(default)]
    pub include_world_entries: bool,
    #[serde(default)]
    pub story_ids: Vec<String>,
    #[serde(default)]
    pub document_ids: Vec<String>,
    #[serde(default)]
    pub world_entry_ids: Vec<String>,
}

/// Carries Export Project Content Response data across the Import export backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExportProjectContentResponse {
    pub package: ExportPackage,
    pub exported_files: Vec<ExportedFile>,
    pub skipped: Vec<ImportExportNotice>,
    pub workspace: ProjectWorkspace,
}

/// Carries Import Clean Project Content Request data across the Import export backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportCleanProjectContentRequest {
    pub project_path: String,
    pub source_paths: Vec<String>,
    #[serde(default)]
    pub import_as: String,
    pub target_story_id: Option<String>,
    pub world_category_id: Option<String>,
}

/// Carries Import Clean Project Content Response data across the Import export backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportCleanProjectContentResponse {
    pub batch: ImportBatch,
    pub imported_items: Vec<ImportedItem>,
    pub skipped: Vec<ImportExportNotice>,
    pub workspace: ProjectWorkspace,
}

/// Implements the default true operation for Import export.
fn default_true() -> bool {
    true
}
