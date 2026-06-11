// Implements context-selection behavior for Inline entity links. These services decide which
// project documents are included while keeping selection traceable.
use std::fs;
use std::path::Path;

use crate::models::context_inline_entity_links::{
    CreateEntityLinkRequest, EntityLinksResponse, ListEntityLinksRequest, RemoveEntityLinkRequest,
};
use crate::models::entity_link::EntityLink;
use crate::models::manuscript_document::ManuscriptDocument;
use crate::services::project_store::json_store::write_json;
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle;
use crate::services::world_store::create_world_entries::read_world_entries;

/// Implements the list entity links operation for Inline entity links.
pub fn list_entity_links(request: ListEntityLinksRequest) -> Result<EntityLinksResponse, String> {
    let root = Path::new(&request.project_path);
    let document = read_document_metadata(root, &request.story_id, &request.document_id)?;
    Ok(EntityLinksResponse {
        links: document.entity_links,
        workspace: project_lifecycle::read_workspace(root)?,
    })
}

/// Implements the create entity link operation for Inline entity links.
pub fn create_entity_link(request: CreateEntityLinkRequest) -> Result<EntityLinksResponse, String> {
    let root = Path::new(&request.project_path);
    let mut document = read_document_metadata(root, &request.story_id, &request.document_id)?;
    let content_path = join_project_path(root, &document.content_path)?;
    let content = fs::read_to_string(content_path).map_err(|error| error.to_string())?;

    if request.range_start >= request.range_end || request.range_end > content.len() {
        return Err("Select valid manuscript text before linking an entry.".to_string());
    }
    if !content.is_char_boundary(request.range_start)
        || !content.is_char_boundary(request.range_end)
    {
        return Err("Entity link range must align to text boundaries.".to_string());
    }
    if !read_world_entries(root)?.iter().any(|entry| entry.id == request.entry_id) {
        return Err("Choose an existing world entry before creating a manuscript link.".to_string());
    }

    let linked_text = request
        .text
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| content[request.range_start..request.range_end].to_string());

    let link = EntityLink {
        id: format!("link_{}_{}_{}", document.id, request.range_start, request.entry_id),
        document_id: document.id.clone(),
        entry_id: request.entry_id,
        range_start: request.range_start,
        range_end: request.range_end,
        text: linked_text,
    };

    document.entity_links.retain(|existing| existing.id != link.id);
    document.entity_links.push(link);
    document.entity_links.sort_by_key(|link| (link.range_start, link.range_end));
    write_document_metadata(root, &request.story_id, &request.document_id, &document)?;

    Ok(EntityLinksResponse {
        links: document.entity_links,
        workspace: project_lifecycle::read_workspace(root)?,
    })
}

/// Implements the remove entity link operation for Inline entity links.
pub fn remove_entity_link(request: RemoveEntityLinkRequest) -> Result<EntityLinksResponse, String> {
    let root = Path::new(&request.project_path);
    let mut document = read_document_metadata(root, &request.story_id, &request.document_id)?;
    document.entity_links.retain(|link| link.id != request.link_id);
    write_document_metadata(root, &request.story_id, &request.document_id, &document)?;

    Ok(EntityLinksResponse {
        links: document.entity_links,
        workspace: project_lifecycle::read_workspace(root)?,
    })
}

/// Implements the read document metadata operation for Inline entity links.
fn read_document_metadata(
    root: &Path,
    story_id: &str,
    document_id: &str,
) -> Result<ManuscriptDocument, String> {
    let metadata_path =
        root.join("stories").join(story_id).join("manuscript").join(format!("{document_id}.json"));
    let content = fs::read_to_string(metadata_path).map_err(|error| error.to_string())?;
    serde_json::from_str(&content).map_err(|error| error.to_string())
}

/// Implements the write document metadata operation for Inline entity links.
fn write_document_metadata(
    root: &Path,
    story_id: &str,
    document_id: &str,
    metadata: &ManuscriptDocument,
) -> Result<(), String> {
    write_json(
        root.join("stories").join(story_id).join("manuscript").join(format!("{document_id}.json")),
        metadata,
    )
}
