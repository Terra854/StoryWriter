//! Reviewed, lossless exchange of selected Markdown bodies and their portable inventory.
//! Publishing a new directory keeps unrelated files and old world notes out of a new copy.
use super::Job;
/// Device-local interrupted export review.
pub mod interrupted;
mod parts;
use crate::{
    models::{
        import_export::{
            ExportPackage, ExportProjectContentRequest, ExportProjectContentResponse, ExportedFile,
            ImportExportNotice,
        },
        manuscript_document::ManuscriptDocument,
        project_workspace::ProjectWorkspace,
        story::Story,
        world_entry::WorldEntry,
    },
    services::{
        document_store::scenes::Chapter,
        project_store::{
            atomic_write::disk_version,
            backup,
            manifest_repository::read_manifest,
            path_safety::join_project_path,
            project_lifecycle::{manuscript_metadata_path, read_workspace_with_check},
        },
    },
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Bound selected source bytes even when a workspace has very large editable files.
const MAX_TOTAL: u64 = 128 * 1024 * 1024;
const MAX_ITEMS: usize = 10_000;
const STALE: &str = "The selected sources or destination changed. Review the export again.";
const LIMIT: &str = "This export is too large. Select fewer items and export in separate groups.";

/// Chapters are never resolved against an implicit or newly active story.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct ChapterId {
    pub story_id: String,
    pub id: String,
}

/// The desktop always enumerates its intended sources, including an explicit world decision.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub project_path: String,
    pub project_id: String,
    pub parent: String,
    pub name: String,
    pub chapters: Vec<ChapterId>,
    pub world_entry_ids: Vec<String>,
    pub include_world_entries: bool,
}

/// Bind approval to the exact sources and destination from the previous review.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyRequest {
    pub selection: Request,
    pub token: String,
}

/// Only the editable inventory is shared. It contains neither absolute paths nor save history.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: String,
    pub version: u32,
    pub files: Vec<Entry>,
}

/// A separate title and summary preserve all authored headings and the exact shape of the prose.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub kind: String,
    pub item_id: String,
    pub title: String,
    pub story_id: Option<String>,
    pub summary: Option<String>,
    pub order: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chunks: Option<Chunks>,
}

/// Version 2 inventories describe all pieces of one logical item. The digest of the
/// entire body detects truncated lists and an incorrect order, even when each file exists.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Chunks {
    pub sha256: String,
    pub files: Vec<Chunk>,
}

/// Each chunk is independently valid UTF-8 with a regular Markdown path and bounded size.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Chunk {
    pub path: String,
    pub bytes: usize,
    pub sha256: String,
}

/// The UI can inspect the complete inventory and warnings without writing any files.
#[derive(Debug, Serialize)]
pub struct Review {
    pub token: String,
    pub files: Vec<Entry>,
    pub warnings: Vec<String>,
    pub target_path: String,
}

/// A single immutable snapshot feeds all staged files. A later scan checks freshness.
struct Snapshot {
    review: Review,
    bodies: Vec<String>,
    destination: PathBuf,
}

/// Reject names that would be device aliases or invalid leaves on a supported desktop.
pub(super) fn portable_name(name: &str) -> Result<(), String> {
    let stem = name.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    if name.is_empty()
        || name.trim() != name
        || name.ends_with('.')
        || name.len() > 160
        || name.chars().any(char::is_control)
        || name.contains(['<', '>', '"', '|', '?', '*', '/', '\\', ':'])
        || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        })
    {
        return Err("Choose a short, portable name without reserved characters.".into());
    }
    Ok(())
}

/// The reviewed leaf must remain a single component of the chosen parent.
fn output_path(request: &Request) -> Result<PathBuf, String> {
    portable_name(&request.name)?;
    backup::destination(Path::new(&request.parent), &request.name)
}

/// The ordinal provides case- and normalization-independent uniqueness and avoids device names.
fn portable_path(folder: &str, order: usize, title: &str) -> String {
    let mut stem = String::new();
    for ch in title.chars() {
        if stem.len() + ch.len_utf8() > 80 {
            break;
        }
        if ch.is_control()
            || ch.is_whitespace()
            || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '.')
        {
            if !stem.is_empty() && !stem.ends_with('-') {
                stem.push('-')
            }
        } else {
            stem.push(ch)
        }
    }
    let stem = stem.trim_matches('-');
    if stem.is_empty() {
        format!("{folder}/{order:04}.md")
    } else {
        format!("{folder}/{order:04}-{stem}.md")
    }
}

/// Refuse links and junctions even when they point back inside the project.
fn regular(path: &Path, dir: bool) -> Result<fs::Metadata, String> {
    let info = fs::symlink_metadata(path)
        .map_err(|_| "A selected source is missing or unreadable. Review the selection.")?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if info.file_attributes() & 0x400 != 0 {
            return Err("Choose sources without redirected paths.".into());
        }
    }
    if (dir && !info.is_dir()) || (!dir && !info.is_file()) {
        return Err("Choose regular project files without links.".into());
    }
    Ok(info)
}

/// Reserve space before reading a body or its sidecar and deny redirected inputs.
fn reserve(path: &Path, remaining: &mut u64) -> Result<(), String> {
    *remaining = remaining.checked_sub(regular(path, false)?.len()).ok_or(LIMIT)?;
    Ok(())
}

/// Keep the public manifest and the rich source versions separate. The latter stay local.
fn append(
    snapshot: &mut Snapshot,
    digest: &mut Sha256,
    entry: Entry,
    body: String,
    version: String,
    keep: bool,
) -> Result<(), String> {
    if entry.title.trim().is_empty()
        || entry.title.contains(['\0', '\n', '\r'])
        || entry.title.len() > 16_384
    {
        return Err("Choose a non-empty, single-line title up to 16 KiB before exporting.".into());
    }
    if body.contains('\0') {
        return Err(format!(
            "{} contains a NUL character and cannot be exchanged as text.",
            entry.title
        ));
    }
    if keep {
        if body.contains("](")
            || body.contains("]:")
            || body.contains("][")
            || body.contains("[[")
            || body.contains("src=")
            || body.contains("href=")
        {
            snapshot.review.warnings.push(format!(
                "{} contains links or images. References remain unchanged and linked files are not copied.",
                entry.title
            ));
        }
        if body.contains("<!--")
            || body.trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n']).starts_with("---")
        {
            snapshot.review.warnings.push(format!(
                "{} may contain private comments or front matter. Editable copies preserve the original text.",
                entry.title
            ));
        }
        snapshot.bodies.push(body);
    }
    digest.update(version);
    snapshot.review.files.push(entry);
    Ok(())
}

/// Select directly from owned source pairs. Do not parse facts or refresh a workspace per entry.
fn capture(request: &Request, job: &Job, keep: bool) -> Result<Snapshot, String> {
    job.check()?;
    let total = request.chapters.len() + request.world_entry_ids.len();
    if total == 0 {
        return Err("Select at least one chapter or world entry.".into());
    }
    if total > MAX_ITEMS {
        return Err(LIMIT.into());
    }
    if request.include_world_entries == request.world_entry_ids.is_empty() {
        return Err("Confirm the world entries you want to share.".into());
    }
    if request.chapters.iter().collect::<HashSet<_>>().len() != request.chapters.len()
        || request.world_entry_ids.iter().collect::<HashSet<_>>().len()
            != request.world_entry_ids.len()
    {
        return Err("Each source can be included only once.".into());
    }
    let root = Path::new(&request.project_path);
    let display = output_path(request)?;
    let (source, destination) = backup::endpoints(root, &display)?;
    regular(&source.join("storywriter.project.json"), false)?;
    if request.project_id.trim().is_empty() || read_manifest(&source)?.id != request.project_id {
        return Err(STALE.into());
    }
    let mut snapshot = Snapshot {
        review: Review {
            token: String::new(),
            files: Vec::with_capacity(total),
            warnings: vec![],
            target_path: display.to_string_lossy().into_owned(),
        },
        bodies: Vec::new(),
        destination,
    };
    let mut remaining = MAX_TOTAL;
    let mut digest = Sha256::new();
    digest.update(
        serde_json::to_vec(&(request, &source, &snapshot.destination))
            .map_err(|e| e.to_string())?,
    );
    let mut stories = HashSet::new();
    let activity = if keep { "Reviewing sources" } else { "Checking for changes" };
    if !request.chapters.is_empty() {
        regular(&source.join("stories"), true)?;
    }
    for chapter in &request.chapters {
        let index = snapshot.review.files.len();
        job.progress(activity, index, total)?;
        let id = &chapter.id;
        let story = &chapter.story_id;
        if story.trim().is_empty() || id.trim().is_empty() {
            return Err("Choose a valid chapter and story.".into());
        }
        let path = manuscript_metadata_path(&source, story, id)?;
        if stories.insert(story) {
            let dir = source.join("stories").join(story);
            regular(&dir, true)?;
            regular(&dir.join("manuscript"), true)?;
            let owner_file = dir.join("story.json");
            reserve(&owner_file, &mut remaining)?;
            let raw =
                fs::read_to_string(owner_file).map_err(|_| "Cannot read the owning story.")?;
            let owner: Story = serde_json::from_str(&raw).map_err(|_| "Invalid owning story.")?;
            if owner.id != *story || owner.project_id != request.project_id {
                return Err(STALE.into());
            }
            digest.update(Sha256::digest(raw.as_bytes()));
        }
        reserve(&path, &mut remaining)?;
        reserve(&path.with_extension("md"), &mut remaining)?;
        let pair = Chapter::load(&source, story, id)?;
        let meta: ManuscriptDocument =
            serde_json::from_str(&pair.raw).map_err(|_| "Invalid chapter metadata.")?;
        let version = pair.version();
        let item = Entry {
            chunks: None,
            path: portable_path("manuscripts", index + 1, &meta.title),
            kind: "manuscript".into(),
            item_id: id.clone(),
            story_id: Some(story.clone()),
            order: index + 1,
            title: meta.title,
            summary: None,
        };
        append(&mut snapshot, &mut digest, item, pair.body, version, keep)?;
    }
    if !request.world_entry_ids.is_empty() {
        regular(&source.join("world"), true)?;
        regular(&source.join("world/entries"), true)?;
    }
    for id in &request.world_entry_ids {
        let index = snapshot.review.files.len();
        job.progress(activity, index, total)?;
        if id.trim().is_empty() || id.contains(['/', '\\', ':']) {
            return Err("Invalid world entry identity.".into());
        }
        let path = source.join("world/entries").join(format!("{id}.json"));
        let notes = path.with_extension("md");
        reserve(&path, &mut remaining)?;
        reserve(&notes, &mut remaining)?;
        let metadata = fs::read_to_string(path).map_err(|_| "Cannot read world entry metadata.")?;
        let entry: WorldEntry =
            serde_json::from_str(&metadata).map_err(|_| "Invalid world entry metadata.")?;
        if entry.id != *id
            || entry.project_id != request.project_id
            || join_project_path(&source, &entry.notes_path)? != notes
        {
            return Err("World entry ownership changed. Review the selection.".into());
        }
        let body = fs::read_to_string(notes).map_err(|_| "Cannot read world notes.")?;
        let version = disk_version(&[Some(&metadata), Some(&body)]);
        let item = Entry {
            chunks: None,
            path: portable_path("world", index + 1, &entry.name),
            kind: "world_entry".into(),
            item_id: id.clone(),
            story_id: None,
            order: index + 1,
            title: entry.name,
            summary: Some(entry.summary),
        };
        append(&mut snapshot, &mut digest, item, body, version, keep)?;
    }
    job.check()?;
    snapshot.review.token = format!("{:x}", digest.finalize());
    Ok(snapshot)
}

/// Review reserves no paths. No draft, source or output file is changed at this step.
pub fn review(request: Request, job: &Job) -> Result<Review, String> {
    let Snapshot { mut review, bodies, .. } = capture(&request, job, true)?;
    parts::plan(&mut review, &bodies, job)?;
    Ok(review)
}

/// Write with create-new semantics even inside the private stage, then verify exact bytes.
fn stage_file(path: &Path, body: &[u8]) -> Result<(), String> {
    let mut output = OpenOptions::new().write(true).create_new(true).open(path).map_err(|_| {
        "Cannot create an export file. Check destination permissions and path length."
    })?;
    output
        .write_all(body)
        .and_then(|_| output.sync_all())
        .map_err(|_| "Cannot write this export. Check available space and permissions.")?;
    drop(output);
    if regular(path, false)?.len() != body.len() as u64
        || fs::read(path).map_err(|_| "Cannot verify this export.")? != body
    {
        return Err("The exported file changed before publication.".into());
    }
    Ok(())
}

/// Only the fresh, unpublished directory receives this attribute. Dot-prefixed names alone
/// stay visible in Explorer. The completed package must be visible after its exclusive rename.
#[cfg(windows)]
fn hide_stage(stage: &Path, hidden: bool) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetFileAttributesW(path: *const u16, attributes: u32) -> i32;
    }
    regular(stage, true)?;
    let path: Vec<_> = stage.as_os_str().encode_wide().chain([0]).collect();
    // Set FILE_ATTRIBUTE_HIDDEN during construction and FILE_ATTRIBUTE_NORMAL for publication.
    let attributes = if hidden { 0x2 } else { 0x80 };
    // SAFETY: The only input is a fresh directory constructed from a valid OS path, with
    // exactly one terminating NUL. No borrowed handle or data survives the call.
    if unsafe { SetFileAttributesW(path.as_ptr(), attributes) } == 0 {
        return Err("Could not set visibility for the unpublished export. Check the destination permissions.".into());
    }
    Ok(())
}

/// Workers briefly share the next index, first error and ordered completion counter. All
/// filesystem work, including the expensive flush and read-back, happens outside this lock.
#[derive(Default)]
struct WriteQueue {
    next: usize,
    completed: usize,
    failure: Option<String>,
}

/// Resolve directories once on the caller, then overlap independent file flushes. Scoped
/// workers borrow the immutable review and join before any inventory write or stage cleanup.
fn stage_bodies(
    stage: &Path,
    entries: &[Entry],
    bodies: &[String],
    job: &Job,
) -> Result<(), String> {
    let count = entries.len();
    if bodies.len() != count {
        return Err(STALE.into());
    }
    job.progress("Writing editable files", 0, count)?;
    let mut folders = HashSet::new();
    for entry in entries {
        job.check()?;
        let path = stage.join(&entry.path);
        let dir = path.parent().ok_or(STALE)?;
        if folders.insert(dir.to_path_buf()) {
            fs::create_dir(dir).map_err(|_| "Cannot create an export subfolder.")?;
        }
    }
    let queue = std::sync::Mutex::new(WriteQueue::default());
    let run = || loop {
        let index = {
            let mut q = queue.lock().unwrap_or_else(|e| e.into_inner());
            if q.failure.is_some() || q.next == count {
                return;
            }
            if let Err(error) = job.check() {
                q.failure = Some(error);
                return;
            }
            let index = q.next;
            q.next += 1;
            index
        };
        let result = parts::write_body(stage, &entries[index], &bodies[index], job);
        let mut q = queue.lock().unwrap_or_else(|e| e.into_inner());
        if q.failure.is_some() {
            return;
        }
        if let Err(error) = result {
            q.failure = Some(error);
            return;
        }
        q.completed += 1;
        if let Err(error) = job.progress("Writing editable files", q.completed, count) {
            q.failure = Some(error);
            return;
        }
    };
    let workers = count.div_ceil(8).clamp(1, 8);
    std::thread::scope(|scope| {
        for _ in 1..workers {
            // Resource contention can lower parallelism safely. The caller also drains the queue.
            if std::thread::Builder::new().spawn_scoped(scope, run).is_err() {
                break;
            }
        }
        run();
    });
    let state = queue.into_inner().map_err(|_| "The export was interrupted.")?;
    if let Some(error) = state.failure {
        return Err(error);
    }
    job.check()
}

/// No unexpected files may accompany the inventory, including in a reused directory name.
fn verify_members(stage: &Path, manifest: &Manifest, job: &Job) -> Result<(), String> {
    let mut expected = HashSet::new();
    expected.insert(stage.join("manifest.json"));
    for entry in &manifest.files {
        let file = stage.join(&entry.path);
        expected.insert(file.parent().ok_or(STALE)?.to_path_buf());
        expected.insert(file);
        if let Some(chunks) = &entry.chunks {
            expected.extend(chunks.files.iter().map(|chunk| stage.join(&chunk.path)));
        }
    }
    let mut folders = vec![stage.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for file in fs::read_dir(folder).map_err(|_| "Cannot inspect the export folder.")? {
            job.check()?;
            let path = file.map_err(|_| "Cannot inspect an export file.")?.path();
            if !expected.remove(&path) {
                return Err("Unexpected files found in the staged export.".into());
            }
            if path.parent() == Some(stage) && path.file_name() != Some("manifest.json".as_ref()) {
                regular(&path, true)?;
                folders.push(path);
            } else {
                regular(&path, false)?;
            }
        }
    }
    if !expected.is_empty() {
        return Err("The staged export is incomplete.".into());
    }
    Ok(())
}

/// Finish all fallible workspace reads before publishing, leaving a single exclusive rename.
fn publish(
    request: &Request,
    snapshot: Snapshot,
    workspace: ProjectWorkspace,
    job: &Job,
    registry: Option<&Path>,
) -> Result<ExportProjectContentResponse, String> {
    let Snapshot { mut review, bodies, destination } = snapshot;
    let groups = parts::plan(&mut review, &bodies, job)?;
    let mut receipt = None;
    backup::publish(&destination, |stage| {
        if let Some(base) = registry {
            receipt = Some(interrupted::track(
                base,
                stage,
                parts::fingerprints(&review.files, &bodies, &groups, job)?,
            )?);
        }
        #[cfg(windows)]
        hide_stage(stage, true)?;
        parts::write(stage, &review.files, &bodies, &groups, job)?;
        // Re-read each guarded pair after the last staged write. An edit while staging
        // invalidates the whole package, even if the editor has already refreshed.
        if capture(request, job, false)?.review.token != review.token {
            return Err(STALE.into());
        }
        job.check()?;
        #[cfg(windows)]
        hide_stage(stage, false)?;
        job.check()
    })?;
    drop(receipt);
    let exported_files = review
        .files
        .into_iter()
        .map(|entry| ExportedFile {
            item_id: entry.item_id,
            kind: entry.kind,
            title: entry.title,
            path: entry.path,
        })
        .collect();
    let included_ids = request
        .chapters
        .iter()
        .map(|c| format!("{}:{}", c.story_id, c.id))
        .chain(request.world_entry_ids.iter().map(|id| format!("world:{id}")))
        .collect();
    Ok(ExportProjectContentResponse {
        package: ExportPackage {
            id: format!("export-{}", Uuid::new_v4()),
            target_path: review.target_path,
            included_ids,
            status: "complete".into(),
        },
        exported_files,
        skipped: vec![],
        workspace,
    })
}

/// Confirm the exact reviewed material. A stale token cannot even create a staging directory.
pub fn apply(request: ApplyRequest, job: &Job) -> Result<ExportProjectContentResponse, String> {
    apply_tracked(request, job, None)
}

/// A desktop operation supplies its device-local recovery folder.
pub(crate) fn apply_tracked(
    request: ApplyRequest,
    job: &Job,
    registry: Option<&Path>,
) -> Result<ExportProjectContentResponse, String> {
    let selection = &request.selection;
    let snapshot = capture(selection, job, true)?;
    if snapshot.review.token != request.token {
        return Err(STALE.into());
    }
    let workspace = read_workspace_with_check(Path::new(&selection.project_path), &|| job.check())?;
    if workspace.project_id != selection.project_id {
        return Err(STALE.into());
    }
    publish(selection, snapshot, workspace, job, registry)
}

/// Existing non-UI callers use empty filters for all items within an enabled class.
/// A supplied filter must be explicit. Never turn a blank or unknown ID into a broad export.
pub fn legacy(
    request: ExportProjectContentRequest,
) -> Result<ExportProjectContentResponse, String> {
    let job = Job::default();
    let root = Path::new(&request.project_path);
    let workspace = read_workspace_with_check(root, &|| job.check())?;
    if !request.include_manuscripts && !request.include_world_entries {
        return Err("Choose manuscript or world content before exporting.".into());
    }
    for ids in [&request.story_ids, &request.document_ids, &request.world_entry_ids] {
        if ids.iter().any(|id| id.is_empty() || id != id.trim())
            || ids.iter().collect::<HashSet<_>>().len() != ids.len()
        {
            return Err("Select valid, distinct export items.".into());
        }
    }
    if request.story_ids.iter().any(|id| !workspace.stories.iter().any(|s| s.id == *id)) {
        return Err("Requested story was not found.".into());
    }
    let chapters: Vec<_> = workspace
        .documents
        .iter()
        .filter(|doc| {
            request.include_manuscripts
                && (request.story_ids.is_empty() || request.story_ids.contains(&doc.story_id))
                && (request.document_ids.is_empty() || request.document_ids.contains(&doc.id))
        })
        .map(|doc| ChapterId { story_id: doc.story_id.clone(), id: doc.id.clone() })
        .collect();
    let world_entry_ids: Vec<_> = workspace
        .world_entries
        .iter()
        .filter(|entry| {
            request.include_world_entries
                && (request.world_entry_ids.is_empty()
                    || request.world_entry_ids.contains(&entry.id))
        })
        .map(|entry| entry.id.clone())
        .collect();
    let mut skipped = vec![];
    for id in &request.document_ids {
        match chapters.iter().filter(|c| c.id == *id).count() {
            0 => skipped.push(ImportExportNotice {
                path: None,
                item_id: Some(id.clone()),
                reason: "Requested manuscript document was not found.".into(),
            }),
            1 => {}
            _ => {
                return Err(
                    "Select a single story before exporting chapters with matching IDs.".into()
                )
            }
        }
    }
    for id in &request.world_entry_ids {
        if !world_entry_ids.contains(id) {
            skipped.push(ImportExportNotice {
                path: None,
                item_id: Some(id.clone()),
                reason: "Requested world entry was not found.".into(),
            })
        }
    }
    if !skipped.is_empty() {
        return Ok(ExportProjectContentResponse {
            package: ExportPackage {
                id: format!("export-{}", Uuid::new_v4()),
                target_path: request.target_path,
                included_ids: vec![],
                status: "skipped".into(),
            },
            exported_files: vec![],
            skipped,
            workspace,
        });
    }
    let target = Path::new(&request.target_path);
    let (parent, name) = if target.is_dir() {
        (target, format!("StoryWriter-{}", Uuid::new_v4().simple()))
    } else {
        (
            target.parent().ok_or("Choose an export folder.")?,
            target
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or("Choose an export folder.")?
                .to_string(),
        )
    };
    let selection = Request {
        project_path: request.project_path,
        project_id: workspace.project_id.clone(),
        parent: parent.to_string_lossy().into_owned(),
        name,
        chapters,
        include_world_entries: !world_entry_ids.is_empty(),
        world_entry_ids,
    };
    let snapshot = capture(&selection, &job, true)?;
    publish(&selection, snapshot, workspace, &job, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_store::project_lifecycle::create_project;
    use std::sync::{atomic::Ordering, Arc, Mutex};

    /// Every file keeps its reviewed body even if later workers finish before earlier ones.
    /// The first failed or cancelled write must stop further scheduling and join the workers.
    #[test]
    fn bounded_writers_preserve_content_and_stop_on_cancel_or_collision() {
        let entries: Vec<_> = (1..=64)
            .map(|i| Entry {
                chunks: None,
                path: portable_path("manuscripts", i, "Duplicate title"),
                kind: "manuscript".into(),
                item_id: i.to_string(),
                title: "Duplicate title".into(),
                story_id: Some("story-main".into()),
                summary: None,
                order: i,
            })
            .collect();
        let bodies: Vec<_> =
            entries.iter().map(|entry| format!("Text {}\r\n", entry.order)).collect();
        for event in ["complete", "cancel", "collision"] {
            let stage = tempfile::tempdir().unwrap();
            let mut job = Job::default();
            let written = Arc::new(Mutex::new(Vec::new()));
            let record = written.clone();
            let cancel = job.stopped.clone();
            job.report = Some(Arc::new(move |_, done, _| {
                record.lock().unwrap().push(done);
                if event == "cancel" && done == 2 {
                    cancel.store(true, Ordering::Release)
                }
            }));
            let mut files = entries.clone();
            if event == "collision" {
                files[1].path = files[0].path.clone();
            }
            let result = stage_bodies(stage.path(), &files, &bodies, &job);
            let progress = written.lock().unwrap();
            if event == "complete" {
                result.unwrap();
                assert_eq!(*progress, (0..=64).collect::<Vec<_>>());
                for (entry, body) in files.iter().zip(&bodies) {
                    assert_eq!(&fs::read_to_string(stage.path().join(&entry.path)).unwrap(), body);
                }
            } else {
                assert!(result.is_err());
                if event == "cancel" {
                    assert_eq!(progress.as_slice(), [0, 1, 2]);
                    assert!(fs::read_dir(stage.path().join("manuscripts")).unwrap().count() <= 9);
                }
            }
        }
    }

    /// On Windows, a dot prefix alone leaves an unfinished package in ordinary Explorer views.
    #[cfg(windows)]
    #[test]
    fn hidden_stage_becomes_visible_only_at_publication() {
        use std::os::windows::fs::MetadataExt;
        let parent = tempfile::tempdir().unwrap();
        let project = create_project(parent.path(), "Book").unwrap();
        let selection = Request {
            project_id: read_manifest(&project.path).unwrap().id,
            project_path: project.path,
            parent: parent.path().to_string_lossy().into_owned(),
            name: "Final".into(),
            chapters: vec![ChapterId { story_id: "story-main".into(), id: "chapter-1".into() }],
            world_entry_ids: vec![],
            include_world_entries: false,
        };
        let mut job = Job::default();
        let token = review(selection.clone(), &job).unwrap().token;
        let probe = parent.path().to_path_buf();
        let hidden = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = hidden.clone();
        job.report = Some(Arc::new(move |phase, _, _| {
            if phase == "Checking for changes" {
                let stage = fs::read_dir(&probe)
                    .unwrap()
                    .flatten()
                    .find(|file| {
                        file.file_name().to_string_lossy().starts_with(".storywriter-copy-")
                    })
                    .unwrap();
                observed
                    .store(stage.metadata().unwrap().file_attributes() & 2 != 0, Ordering::Release);
            }
        }));
        apply(ApplyRequest { selection, token }, &job).unwrap();
        assert!(hidden.load(Ordering::Acquire));
        assert_eq!(fs::metadata(parent.path().join("Final")).unwrap().file_attributes() & 2, 0);
    }

    /// Use real local files and throw a deterministic failure after all bytes are staged.
    /// The author-facing path stays absent or retains the competing writer's contents.
    #[test]
    fn interrupted_or_changed_stage_never_appears_as_a_completed_package() {
        for event in ["cancel", "external edit", "collision"] {
            let parent = tempfile::tempdir().unwrap();
            let project = create_project(parent.path(), "Draft").unwrap();
            let root = Path::new(&project.path);
            let output = parent.path().join("Public");
            let source = root.join("stories/story-main/manuscript/chapter-1.md");
            let selection = Request {
                project_path: project.path.clone(),
                project_id: read_manifest(root).unwrap().id,
                parent: parent.path().to_string_lossy().into_owned(),
                name: "Public".into(),
                chapters: vec![ChapterId { story_id: "story-main".into(), id: "chapter-1".into() }],
                world_entry_ids: vec![],
                include_world_entries: false,
            };
            let mut job = Job::default();
            let token = review(selection.clone(), &job).unwrap().token;
            let stopped = job.stopped.clone();
            let path = output.clone();
            job.report = Some(Arc::new(move |phase, _, _| {
                if phase == "Checking for changes" {
                    match event {
                        "cancel" => stopped.store(true, Ordering::Release),
                        "external edit" => fs::write(&source, "A newer draft").unwrap(),
                        _ => {
                            fs::create_dir(&path).unwrap();
                            fs::write(path.join("manifest.json"), "already here").unwrap();
                        }
                    }
                }
            }));
            assert!(apply(ApplyRequest { selection, token }, &job).is_err(), "{event}");
            if event == "collision" {
                assert_eq!(
                    fs::read_to_string(output.join("manifest.json")).unwrap(),
                    "already here"
                );
                assert_eq!(fs::read_dir(&output).unwrap().count(), 1);
            } else {
                assert!(!output.exists());
            }
            assert!(fs::read_dir(parent.path()).unwrap().all(|item| {
                !item.unwrap().file_name().to_string_lossy().starts_with(".storywriter-copy-")
            }));
        }
    }
}
