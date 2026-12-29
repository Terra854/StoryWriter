//! Explicit review moves only verified older daily copies to a separate directory on the
//! same volume. No arbitrary deletion, prefix sweeps, or automatic pruning take place.
use super::super::{destination, protect_envelopes, publish_exclusive, storage};
use super::{receipts::Catalog, INVALID};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use uuid::Uuid;

/// Names are supplied by native code for display only. The UI never submits paths to move.
#[derive(Debug, Serialize)]
pub(super) struct Candidate {
    name: String,
    bytes: u64,
}

/// Usage measures logical payload bytes. The filesystem may allocate additional space.
#[derive(Debug, Serialize)]
pub(super) struct Review {
    pub token: String,
    pub minimum: Option<usize>,
    pub verified: usize,
    pub protected: usize,
    pub bytes: u64,
    pub recoverable: u64,
    pub candidates: Vec<Candidate>,
}

/// Protect manual and legacy copies by construction: only this exact catalog participates.
/// Missing, altered and unreadable copies never count towards the selected survivor floor.
pub(super) fn review(catalog: &Catalog, minimum: Option<usize>) -> Result<Review, String> {
    if minimum == Some(0) {
        return Err("Keep at least one verified daily copy.".into());
    }
    let mut valid = Vec::new();
    let mut protected = 0;
    let mut bytes = 0u64;
    for copy in catalog.copies.iter().filter(|r| r.retired.is_none()) {
        if catalog.validate(copy).is_err() {
            protected += 1;
            continue;
        }
        bytes = bytes.checked_add(copy.bytes).ok_or(INVALID)?;
        valid.push(copy.name.as_str());
    }
    if valid.last().copied() != catalog.copies.last().map(|r| r.name.as_str()) || valid.is_empty() {
        return Err("The newest daily copy could not be verified. Nothing can be moved.".into());
    }
    let count = valid.len().saturating_sub(minimum.unwrap_or(usize::MAX));
    let token = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(catalog, minimum, &valid)).map_err(|_| INVALID)?)
    );
    let selected: std::collections::HashSet<_> = valid.iter().copied().take(count).collect();
    let candidates: Vec<_> = catalog
        .copies
        .iter()
        .filter(|r| selected.contains(r.name.as_str()))
        .map(|r| Candidate { name: r.name.clone(), bytes: r.bytes })
        .collect();
    let recoverable = candidates.iter().map(|r| r.bytes).sum();
    Ok(Review { token, minimum, verified: valid.len(), protected, bytes, recoverable, candidates })
}

/// The application lock covers the fresh review and all moves. If a concurrent external
/// change interrupts work, preserve both locations and tell the author where to look.
pub(super) fn apply(
    path: &Path,
    catalog: &mut Catalog,
    minimum: usize,
    token: &str,
) -> Result<String, String> {
    apply_with_move(path, catalog, minimum, token, publish_exclusive)
}

/// Inject the rename boundary in tests to simulate an unavailable drive midway through a batch.
pub(super) fn apply_with_move(
    path: &Path,
    catalog: &mut Catalog,
    minimum: usize,
    token: &str,
    mut move_folder: impl FnMut(&Path, &Path) -> Result<(), String>,
) -> Result<String, String> {
    let plan = review(catalog, Some(minimum))?;
    if plan.token != token || plan.candidates.is_empty() {
        return Err("The reviewed copies changed or none are eligible. Review again.".into());
    }
    protect_envelopes(&catalog.parent)?;
    let group = format!("StoryWriter retired copies {}", Uuid::new_v4());
    let target = destination(&catalog.parent, &group)?;
    fs::create_dir(&target)
        .map_err(|_| "Cannot create a separate folder for the reviewed copies.")?;
    let target_id = storage::directory_id(&target)?;
    let moved = (|| {
        for row in &plan.candidates {
            catalog.check_roots(&catalog.source, &catalog.project_id)?;
            if storage::directory_id(&target)? != target_id {
                return Err(INVALID.into());
            }
            let i = catalog.copies.iter().position(|r| r.name == row.name).ok_or(INVALID)?;
            let source = catalog.validate(&catalog.copies[i])?;
            let child = destination(&target, &row.name)?;
            move_folder(&source, &child)?;
            // A failed receipt write may leave this child in the retired folder. It can
            // still be restored there. An absent original can never be selected again.
            catalog.copies[i].retired = Some(group.clone());
            catalog.save(path)?;
        }
        Ok::<(), String>(())
    })();
    if moved.is_err() {
        return Err(format!("Cleanup stopped. Check both the original location and {} before reviewing again. No copies were deleted.",target.display()));
    }
    Ok(target.to_string_lossy().into_owned())
}
