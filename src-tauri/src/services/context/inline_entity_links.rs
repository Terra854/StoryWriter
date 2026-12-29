//! Bind explicit author choices to verified original editor ranges. Reads never rewrite metadata.
use crate::models::{
    context_inline_entity_links::{
        BindEntityLinkRequest, BoundEntityLinks, CreateEntityLinkRequest, EntityLinksResponse,
        LinkOwner, LinkReviewOwner, ListEntityLinksRequest, RemoveEntityLinkRequest,
    },
    entity_link::EntityLink,
    manuscript_document::ManuscriptDocument,
    story_memory::{make_anchor, EvidenceAnchor, SourceKey},
    world_entry::WorldEntry,
};
use crate::services::{
    project_store::{
        atomic_write::{check_version, disk_version, SaveTransaction},
        manifest_repository::read_manifest,
        project_lifecycle::{self, manuscript_metadata_path},
    },
    world_store::create_world_entries::read_world_entries,
};
use std::{fs, path::Path};

/// Overlay only owned fields. Preserve extension data on the link, anchor, and source.
pub(crate) fn patch_link(
    original: &serde_json::Value,
    link: &EntityLink,
) -> Result<serde_json::Value, String> {
    /// Object fields may contain authoring-tool metadata at any depth.
    fn overlay(target: &mut serde_json::Value, value: serde_json::Value) {
        if let (Some(fields), Some(changes)) = (target.as_object_mut(), value.as_object()) {
            for (key, next) in changes {
                overlay(fields.entry(key).or_insert(serde_json::Value::Null), next.clone());
            }
        } else {
            *target = value;
        }
    }
    let mut updated = original.clone();
    overlay(&mut updated, serde_json::to_value(link).map_err(|_| "Invalid link.")?);
    Ok(updated)
}

/// Match by persisted identity, not list order, when the author rebinds or removes a name.
pub(crate) fn patched_links(
    raw: &serde_json::Value,
    links: &[EntityLink],
) -> Result<serde_json::Value, String> {
    let mut originals = std::collections::HashMap::new();
    for row in raw["entity_links"].as_array().into_iter().flatten().rev() {
        if let Some(id) = row["id"].as_str() {
            originals.entry(id).or_insert_with(Vec::new).push(row);
        }
    }
    links
        .iter()
        .map(|link| {
            let raw = originals.get_mut(link.id.as_str()).and_then(Vec::pop);
            patch_link(raw.unwrap_or(&serde_json::Value::Null), link)
        })
        .collect::<Result<Vec<_>, _>>()
        .map(serde_json::Value::Array)
}

/// Anchor identity is independent of position in the sidebar or the document's current title.
fn identity(project: &str, document: &ManuscriptDocument) -> SourceKey {
    SourceKey {
        project_id: project.into(),
        kind: "manuscript".into(),
        story_id: Some(document.story_id.clone()),
        document_id: document.id.clone(),
    }
}

/// Old versions stored byte ranges without context. Upgrade only when those exact bytes
/// still select the only occurrence. Never infer an owner from a similarly named entry.
fn legacy_anchor(
    link: &EntityLink,
    source: &SourceKey,
    title: &str,
    original: &str,
) -> Option<EvidenceAnchor> {
    if link.text.trim().is_empty()
        || original.get(link.range_start..link.range_end) != Some(link.text.as_str())
    {
        return None;
    }
    let (start, end, _) = crate::services::ai_harness::text_edit::find_unique_text_range(
        original,
        &link.text,
        "Entity link",
    )
    .ok()?;
    make_anchor(source.clone(), "body", title, None, original, start, end)
}

mod resolution;
pub(crate) use resolution::resolve_links;

/// Recheck persisted choices against the supplied editor text, including an intentionally
/// empty draft. Scope has already filtered the world entry set before this call.
pub fn links_for_draft(
    root: &Path,
    story_id: &str,
    document_id: &str,
    text: &str,
    entries: &[WorldEntry],
) -> Result<Vec<EntityLink>, String> {
    let path = manuscript_metadata_path(root, story_id, document_id)?;
    let raw = fs::read_to_string(&path).map_err(|_| "Missing manuscript metadata.")?;
    let mut document: ManuscriptDocument =
        serde_json::from_str(&raw).map_err(|_| "Invalid manuscript metadata.")?;
    if document.id != document_id || document.story_id != story_id {
        return Err("Document identity mismatch.".into());
    }
    if !document.entity_links.is_empty() {
        let previous =
            fs::read_to_string(path.with_extension("md")).map_err(|_| "Missing manuscript.")?;
        resolve_links(&mut document, &read_manifest(root)?.id, &previous, text, entries);
    }
    Ok(document.entity_links)
}

/// Return current locations without changing the saved bytes or optimistic disk version.
pub fn list_entity_links(request: ListEntityLinksRequest) -> Result<EntityLinksResponse, String> {
    let root = Path::new(&request.project_path);
    let document = project_lifecycle::read_document(root, &request.story_id, &request.document_id)?;
    Ok(EntityLinksResponse {
        links: document.entity_links,
        workspace: project_lifecycle::read_workspace(root)?,
    })
}

/// The interactive command always requires a nonblank exact quote and a saved disk version.
pub fn bind_entity_link(request: BindEntityLinkRequest) -> Result<BoundEntityLinks, String> {
    let owner = local_owner(Path::new(&request.link.project_path))?;
    bind_reviewed(request, &owner)
}

/// Legacy native callers have no UI session. Desktop commands always pass their opened owner.
fn local_owner(root: &Path) -> Result<LinkReviewOwner, String> {
    Ok(LinkReviewOwner {
        project_id: read_manifest(root)?.id,
        resolved_root: fs::canonicalize(root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .into_owned(),
    })
}

/// Validate an interactive choice against the project that supplied the reviewed text.
pub(crate) fn bind_reviewed(
    request: BindEntityLinkRequest,
    owner: &LinkReviewOwner,
) -> Result<BoundEntityLinks, String> {
    if request.expected_disk_version.is_empty()
        || request.link.text.as_deref().is_none_or(|text| text.trim().is_empty())
    {
        return Err("Save the document and select the exact text before linking.".into());
    }
    create(
        request.link,
        Some(&request.expected_disk_version),
        request.replace_link_id.as_deref(),
        owner,
    )
}

/// Legacy callers can omit the quote. The command derives it from the current locked file.
pub fn create_entity_link(request: CreateEntityLinkRequest) -> Result<EntityLinksResponse, String> {
    let workspace = project_lifecycle::read_workspace(Path::new(&request.project_path))?;
    let result = create_reviewed(
        request,
        &LinkReviewOwner {
            project_id: workspace.project_id.clone(),
            resolved_root: workspace.resolved_root.clone(),
        },
    )?;
    Ok(legacy_response(workspace, result))
}

/// The older command still requires a matching open project before using its offset.
pub(crate) fn create_reviewed(
    request: CreateEntityLinkRequest,
    owner: &LinkReviewOwner,
) -> Result<BoundEntityLinks, String> {
    create(request, None, None, owner)
}

/// Preserve all other bindings. Overlapping partial targets require an explicit removal first.
fn create(
    request: CreateEntityLinkRequest,
    expected: Option<&str>,
    replace_id: Option<&str>,
    owner: &LinkReviewOwner,
) -> Result<BoundEntityLinks, String> {
    let root = Path::new(&request.project_path);
    update(
        root,
        owner,
        &request.story_id,
        &request.document_id,
        expected,
        |document, project, content, entries| {
            if !entries
                .iter()
                .any(|entry| entry.id == request.entry_id && entry.project_id == project)
            {
                return Err(
                    "Choose an existing world entry before creating a manuscript link.".into()
                );
            }
            let anchor = make_anchor(
                identity(project, document),
                "body",
                &document.title,
                None,
                content,
                request.range_start,
                request.range_end,
            )
            .ok_or("Select valid manuscript text before linking an entry.")?;
            if anchor.quote.trim().is_empty()
                || request.text.as_ref().is_some_and(|text| *text != anchor.quote)
            {
                return Err("The selected text changed. Reload the document before linking.".into());
            }
            let mut existing_id = None;
            if let Some(id) = replace_id {
                let previous = document
                    .entity_links
                    .iter()
                    .find(|old| {
                        old.id == id && old.text == anchor.quote && old.status != "verified"
                    })
                    .ok_or("This unresolved link changed. Reload before linking.")?;
                existing_id = Some(previous.id.clone());
            }
            for old in &document.entity_links {
                if old.range_start == anchor.start
                    && old.range_end == anchor.end
                    && old.text == anchor.quote
                    && replace_id.is_none()
                {
                    existing_id = Some(old.id.clone());
                } else if old.status == "verified"
                    && old.range_start < anchor.end
                    && anchor.start < old.range_end
                {
                    return Err("Remove the overlapping link first.".into());
                }
            }
            // A stale range on a different unresolved binding is not consent to delete it.
            document.entity_links.retain(|old| existing_id.as_ref() != Some(&old.id));
            document.entity_links.push(EntityLink {
                id: existing_id.unwrap_or_else(|| format!("link_{}", uuid::Uuid::new_v4())),
                document_id: document.id.clone(),
                entry_id: request.entry_id.clone(),
                range_start: anchor.start,
                range_end: anchor.end,
                text: anchor.quote.clone(),
                status: "verified".into(),
                anchor: Some(anchor),
            });
            document.entity_links.sort_by_key(|link| (link.range_start, link.range_end));
            Ok(())
        },
    )
}

/// Remove only the chosen binding. Concurrent unrelated changes remain in the original metadata.
pub fn remove_entity_link(request: RemoveEntityLinkRequest) -> Result<EntityLinksResponse, String> {
    let workspace = project_lifecycle::read_workspace(Path::new(&request.project_path))?;
    let result = remove_reviewed(
        request,
        &LinkReviewOwner {
            project_id: workspace.project_id.clone(),
            resolved_root: workspace.resolved_root.clone(),
        },
    )?;
    Ok(legacy_response(workspace, result))
}

/// Never remove a link from a replacement project reached through the same path.
pub(crate) fn remove_reviewed(
    request: RemoveEntityLinkRequest,
    owner: &LinkReviewOwner,
) -> Result<BoundEntityLinks, String> {
    update(
        Path::new(&request.project_path),
        owner,
        &request.story_id,
        &request.document_id,
        None,
        |doc, _, _, _| {
            doc.entity_links.retain(|link| link.id != request.link_id);
            Ok(())
        },
    )
}

/// Legacy commands still return a workspace. Acquire it before writing so a damaged
/// sibling cannot turn a committed operation into a reported failure.
fn legacy_response(
    mut workspace: crate::models::project_workspace::ProjectWorkspace,
    result: BoundEntityLinks,
) -> EntityLinksResponse {
    if let Some(doc) = workspace
        .documents
        .iter_mut()
        .find(|d| d.id == result.document_id && d.story_id == result.story_id)
    {
        doc.entity_links.clone_from(&result.links);
    }
    EntityLinksResponse { links: result.links, workspace }
}

/// Link changes participate in normal editor recovery. Stage the unchanged body as a read
/// dependency, so an external edit between validation and publication also causes conflict.
fn update(
    root: &Path,
    owner: &LinkReviewOwner,
    story: &str,
    id: &str,
    expected: Option<&str>,
    change: impl FnOnce(&mut ManuscriptDocument, &str, &str, &[WorldEntry]) -> Result<(), String>,
) -> Result<BoundEntityLinks, String> {
    let mut tx =
        SaveTransaction::begin_review(root, &owner.project_id, Path::new(&owner.resolved_root))?;
    let path = manuscript_metadata_path(root, story, id)?;
    let raw = fs::read_to_string(&path).map_err(|_| "Missing manuscript metadata.")?;
    let mut document: ManuscriptDocument =
        serde_json::from_str(&raw).map_err(|_| "Invalid manuscript metadata.")?;
    let body = path.with_extension("md");
    if document.id != id
        || document.story_id != story
        || crate::services::project_store::path_safety::join_project_path(
            root,
            &document.content_path,
        )? != body
    {
        return Err("Document identity mismatch.".into());
    }
    let content = fs::read_to_string(&body).map_err(|_| "Missing manuscript.")?;
    check_version(expected, &disk_version(&[Some(&raw), Some(&content)]))?;
    let entries = read_world_entries(root)?;
    let project = read_manifest(root)?.id;
    resolve_links(&mut document, &project, &content, &content, &entries);
    change(&mut document, &project, &content, &entries)?;
    // Change only the link list, preserving fields introduced by other editors or extensions.
    let mut fields: serde_json::Value =
        serde_json::from_str(&raw).map_err(|_| "Invalid manuscript metadata.")?;
    fields["entity_links"] = patched_links(&fields, &document.entity_links)?;
    let updated = format!(
        "{}\n",
        serde_json::to_string_pretty(&fields).map_err(|_| "Invalid manuscript metadata.")?
    );
    let version = disk_version(&[Some(&updated), Some(&content)]);
    tx.stage(&body, Some(content.clone()), content)?;
    tx.stage(&path, Some(raw), updated)?;
    tx.commit()?;
    Ok(BoundEntityLinks {
        links: document.entity_links,
        workspace: LinkOwner {
            project_id: project,
            root_path: root.to_string_lossy().into_owned(),
        },
        story_id: story.into(),
        document_id: id.into(),
        disk_version: version,
    })
}
