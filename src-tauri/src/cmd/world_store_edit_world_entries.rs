// Exposes World store edit world entries operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_edit_manuscript_text::SaveGuard;
use crate::models::world_store_edit_world_entries::{
    ApplyWorldEntryEditProposalRequest, ReadWorldEntryRequest, RejectWorldEntryEditProposalRequest,
    SaveWorldNotesRequest, UpdateWorldEntryRequest, WorldEntryDetailsResponse,
    WorldEntryEditProposalRequest, WorldEntryEditProposalResponse, WorldTabSnapshot,
};
use crate::services::world_store::edit_world_entries::tab;

/// Read competing identities and publish the reviewed metadata off the UI thread.
#[tauri::command]
pub async fn save_world_metadata(
    request: crate::services::world_store::edit_world_entries::metadata::Request,
) -> Result<crate::services::world_store::edit_world_entries::metadata::Outcome, String> {
    super::project::project_io(move || {
        crate::services::world_store::edit_world_entries::metadata::save(request)
    })
    .await
}

/// Read only a single tab. An explicit review also validates its cited sources.
#[tauri::command]
pub fn read_world_tab(
    request: ReadWorldEntryRequest,
    guard: SaveGuard,
    loaded_documents: Option<Vec<crate::models::search_result::SearchLoadedDocument>>,
) -> Result<WorldTabSnapshot, String> {
    tab::read_world_tab(request, &guard, loaded_documents.as_deref())
}

/// Commit prose without replacing metadata, proposals or authored assertions.
#[tauri::command]
pub fn save_world_notes(
    request: SaveWorldNotesRequest,
    guard: SaveGuard,
) -> Result<WorldTabSnapshot, String> {
    tab::save_world_notes(request, &guard)
}

/// Handles the read world entry Tauri command by validating inputs and delegating to backend
/// services.
pub fn read_world_entry(
    request: ReadWorldEntryRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    crate::services::world_store::edit_world_entries::read_world_entry(request)
}

/// Use the same interpretation as search and provider disclosure when a scene is selected.
#[tauri::command(rename = "read_world_entry")]
pub fn read_world_entry_checked(
    request: ReadWorldEntryRequest,
    temporal: Option<crate::models::story_memory::ScenePolicy>,
    guard: SaveGuard,
) -> Result<WorldEntryDetailsResponse, String> {
    crate::services::world_store::edit_world_entries::read_world_entry_bound(
        request,
        Some(tab::owner(&guard)?),
        temporal.as_ref(),
    )
}

/// Handles the update world entry Tauri command by validating inputs and delegating to backend
/// services.
pub fn update_world_entry(
    request: UpdateWorldEntryRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    crate::services::world_store::edit_world_entries::update_world_entry(request)
}

/// Handles the propose world entry edit Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn propose_world_entry_edit(
    request: WorldEntryEditProposalRequest,
) -> Result<WorldEntryEditProposalResponse, String> {
    crate::services::world_store::edit_world_entries::propose_world_entry_edit(request)
}

/// Handles the accept world entry edit proposal Tauri command by validating inputs and
/// delegating to backend services.
pub fn accept_world_entry_edit_proposal(
    request: ApplyWorldEntryEditProposalRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    crate::services::world_store::edit_world_entries::accept_world_entry_edit_proposal(request)
}

/// Handles the reject world entry edit proposal Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn reject_world_entry_edit_proposal(
    request: RejectWorldEntryEditProposalRequest,
) -> Result<WorldEntryEditProposalResponse, String> {
    crate::services::world_store::edit_world_entries::reject_world_entry_edit_proposal(request)
}

/// Check the presence of every boundary for an explicit timing edit. Serde normally
/// maps both an omitted optional field and an intentional clear to `None` in old requests.
#[tauri::command]
pub fn review_world_fact(
    request: serde_json::Value,
    guard: SaveGuard,
    loaded_documents: Option<Vec<crate::models::search_result::SearchLoadedDocument>>,
) -> Result<WorldEntryDetailsResponse, String> {
    if request["action"] == "timing"
        && ["valid_from", "valid_to", "valid_from_order", "valid_to_order"]
            .iter()
            .any(|key| request.get(*key).is_none())
    {
        return Err("Review both timing boundaries before saving.".into());
    }
    let request = serde_json::from_value(request).map_err(|_| "Invalid fact review request.")?;
    crate::services::world_store::edit_world_entries::review_world_fact_bound(
        request,
        loaded_documents.as_deref().unwrap_or(&[]),
        Some(tab::owner(&guard)?),
    )
}

/// Versioned editor saves retain the attribution captured at the review boundary.
#[tauri::command(rename = "update_world_entry")]
pub fn update_world_entry_checked(
    request: UpdateWorldEntryRequest,
    guard: Option<crate::models::document_store_edit_manuscript_text::SaveGuard>,
) -> Result<WorldEntryDetailsResponse, String> {
    let guard = guard.unwrap_or_default();
    super::project::reviewed_write_version(guard.expected_disk_version.as_deref())?;
    crate::services::world_store::edit_world_entries::update_world_entry_bound(
        request,
        guard.revision_source.as_deref().unwrap_or("manual"),
        guard.revision_summary.as_deref().unwrap_or("Saved world entry"),
        guard.expected_disk_version.as_deref(),
        Some(tab::owner(&guard)?),
    )
}

/// A direct write requires explicit review of this specific, still-current proposal.
#[tauri::command(rename = "accept_world_entry_edit_proposal")]
pub fn accept_world_entry_edit_proposal_checked(
    request: ApplyWorldEntryEditProposalRequest,
    reviewed_id: Option<String>,
) -> Result<WorldEntryDetailsResponse, String> {
    if reviewed_id.as_deref() != Some(request.proposal.id.as_str()) {
        return Err("Review and confirm this world entry change first.".into());
    }
    accept_world_entry_edit_proposal(request)
}
