//! Build a single public edition from versioned chapter pairs. Publication can only use the
//! reviewed bytes, so renderer timestamps, font choices and later settings cannot change a copy.
use super::{office, pdf, profiles, prose, Edition, Job, Profile, Section};
use crate::{
    models::manuscript_document::ManuscriptDocument,
    services::{
        document_store::scenes::Chapter,
        project_store::{
            atomic_write::{disk_version, write_new_atomic, SaveTransaction},
            backup,
            project_lifecycle::{manuscript_metadata_path, word_count},
        },
    },
};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashSet, VecDeque},
    fs,
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use uuid::Uuid;

/// Scene ordinals apply only to the exact chapter version shown by the outline.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    id: String,
    scenes: Option<Vec<usize>>,
    version: Option<String>,
}

/// A single story and explicit ordered choices. Empty lists never imply all chapters.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    project_path: String,
    project_id: String,
    story_id: String,
    chapters: Vec<Choice>,
    format: String,
    profile: Profile,
}

/// Rich formats share a reading preview. PDF also returns the exact paginated artifact.
#[derive(Serialize, Debug)]
pub struct Review {
    pub token: String,
    /// Reuse the same public label for the suggested filename and the published book.
    pub public_title: String,
    /// Only approved public ranges are exposed. No manuscript or file paths are embedded.
    pub styles: Vec<prose::ProofSpan>,
    pub preview: String,
    pub pdf: Option<String>,
    pub warnings: Vec<String>,
    pub words: usize,
    pub chapters: usize,
}

/// The client can choose a destination but cannot alter reviewed content at commit.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Destination {
    token: String,
    project_path: String,
    project_id: String,
    parent: String,
    name: String,
}

/// The actual new file, returned only after exclusive publication succeeds.
#[derive(Serialize, Debug)]
pub struct Published {
    pub path: String,
}

/// A qualified version is small enough to retain without storing a second copy of the manuscript.
struct Source {
    id: String,
    title: String,
    version: String,
}

/// A review is private, short-lived and cannot be restored across desktop restarts.
struct Artifact {
    token: String,
    created: Instant,
    root: String,
    project: String,
    story: String,
    format: String,
    settings: String,
    sources: Vec<Source>,
    bytes: Vec<u8>,
}
static REVIEWS: Mutex<VecDeque<Arc<Artifact>>> = Mutex::new(VecDeque::new());
const EXPIRED: &str = "This preview expired. Review the book again before publishing.";
const MAX_BYTES: usize = 32 * 1024 * 1024;

/// Keep only recent artifacts under one memory budget even when a webview disappears.
fn prune(reviews: &mut VecDeque<Arc<Artifact>>) {
    reviews.retain(|file| file.created.elapsed() < Duration::from_secs(30 * 60));
    while reviews.len() > 8 || reviews.iter().map(|f| f.bytes.len()).sum::<usize>() > 2 * MAX_BYTES
    {
        reviews.pop_front();
    }
}

/// Remove private bytes as soon as the dialog invalidates or closes a review.
pub fn discard(token: &str) {
    if let Ok(mut files) = REVIEWS.lock() {
        files.retain(|file| file.token != token)
    }
}

/// Load only ordinary files belonging to this chapter, including an upper bound before reading.
fn chapter(root: &Path, story: &str, id: &str) -> Result<Chapter, String> {
    let path = manuscript_metadata_path(root, story, id)?;
    for file in [&path, &path.with_extension("md")] {
        let meta = fs::symlink_metadata(file).map_err(|_| "A chapter file is unavailable.")?;
        if !meta.is_file() || meta.len() > MAX_BYTES as u64 {
            return Err("Chapter files must be regular files of at most 32 MiB.".into());
        }
    }
    Chapter::load(root, story, id)
}

/// Both the story file and the optional profile are part of the review, even with manual overrides.
fn settings(root: &Path, project: &str, story: &str) -> Result<String, String> {
    let (file, profile) = profiles::current(root, project, story)?;
    let owner = fs::read_to_string(file.with_file_name("story.json"))
        .map_err(|_| "Cannot read story settings.")?;
    Ok(disk_version(&[Some(&owner), profile.as_deref()]))
}

impl Artifact {
    /// A second complete read closes the mixed-version window of a sequential first pass.
    fn verify(&self, job: &Job) -> Result<(), String> {
        let root = Path::new(&self.root);
        if settings(root, &self.project, &self.story)? != self.settings {
            return Err("The story or publication settings changed. Review again.".into());
        }
        for (i, source) in self.sources.iter().enumerate() {
            job.progress("Checking saved chapters", i, self.sources.len())?;
            if !chapter(root, &self.story, &source.id)
                .is_ok_and(|current| current.version() == source.version)
            {
                return Err(format!(
                    "“{}” changed or became unavailable. Review the manuscript again.",
                    source.title
                ));
            }
        }
        job.check()
    }
}

/// Compose the ordered book once. Scene plans, summaries and model records never enter a renderer.
pub fn review(request: Request, job: &Job) -> Result<Review, String> {
    job.check()?;
    let root = Path::new(&request.project_path);
    profiles::validate(&request.profile)?;
    if request.profile.title.trim().is_empty() {
        return Err("Give this edition a title.".into());
    }
    if request.chapters.is_empty() || request.chapters.len() > 10000 {
        return Err("Choose between 1 and 10,000 chapters from one story.".into());
    }
    if !matches!(request.format.as_str(), "md" | "txt" | "docx" | "epub" | "pdf") {
        return Err("Choose a supported publication format.".into());
    }
    let before = settings(root, &request.project_id, &request.story_id)?;
    let mut profile = request.profile;
    profile.presets.clear();
    let mut notes = BTreeSet::new();
    for field in [
        &mut profile.title,
        &mut profile.byline,
        &mut profile.rights,
        &mut profile.layout.separator,
    ] {
        *field = prose::label(field, &mut notes);
    }
    if profile.title.is_empty() {
        return Err("Provide a visible title for this edition.".into());
    }
    let mut sections =
        vec![prose::matter(&profile.title, &[&profile.dedication, &profile.front], &mut notes)?];
    for value in [&profile.rights, &profile.byline] {
        if !value.is_empty() {
            sections[0].blocks.insert(
                0,
                super::Block {
                    heading: 0,
                    runs: vec![super::Run { text: value.clone(), ..Default::default() }],
                },
            );
        }
    }
    let mut sources = Vec::new();
    let mut seen = HashSet::new();
    let mut size = 0;
    let mut warnings = Vec::new();
    for (index, choice) in request.chapters.iter().enumerate() {
        job.progress("Reading saved chapters", index, request.chapters.len())?;
        if !seen.insert(&choice.id) {
            return Err("Each selected chapter may appear only once.".into());
        }
        let saved = chapter(root, &request.story_id, &choice.id)
            .map_err(|reason| format!("Cannot compile chapter {}. {reason}", choice.id))?;
        size += saved.body.len() + saved.raw.len();
        if size > MAX_BYTES {
            return Err("This selection exceeds 32 MiB. Compile fewer chapters at once.".into());
        }
        let meta: ManuscriptDocument =
            serde_json::from_str(&saved.raw).map_err(|_| "Invalid chapter details.")?;
        let version = saved.version();
        if (choice.scenes.is_some() && choice.version.is_none())
            || choice.version.as_ref().is_some_and(|v| v != &version)
        {
            if choice.scenes.is_none() {
                return Err(format!(
                    "“{}” changed on disk. Reload or review the saved copy.",
                    meta.title
                ));
            }
            return Err(format!(
                "“{}” has changed. Reload its scenes before compiling.",
                meta.title
            ));
        }
        let mut local = BTreeSet::new();
        let blocks = prose::chapter(
            &saved.body,
            choice.scenes.as_deref(),
            &profile.layout.separator,
            &mut local,
        )
        .map_err(|reason| format!("“{}” — {reason}", meta.title))?;
        let title = prose::label(&meta.title, &mut local);
        if blocks.is_empty() {
            local.insert("No visible prose in this selection.");
        }
        warnings.extend(local.into_iter().map(|reason| format!("{} — {reason}", meta.title)));
        sections.push(Section { heading: prose::heading(&profile.layout, index, &title), blocks });
        sources.push(Source { id: choice.id.clone(), title: meta.title, version });
    }
    if !profile.back.trim().is_empty() {
        sections.push(prose::matter("", &[&profile.back], &mut notes)?)
    }
    warnings.extend(notes.into_iter().map(String::from));
    let book = Edition { profile, sections };
    job.progress("Preparing reading copy", 0, 1)?;
    let (preview, styles) = prose::text(&book, &request.format, &mut warnings);
    let words = book
        .sections
        .iter()
        .flat_map(|s| &s.blocks)
        .map(|b| {
            // Count across emphasis boundaries with the same punctuation rules as the editor.
            let paragraph = b.runs.iter().map(|r| r.text.as_str()).collect::<String>();
            word_count(&paragraph)
        })
        .sum();
    let bytes = match request.format.as_str() {
        "docx" => office::docx(&book, job, &mut warnings)?,
        "epub" => office::epub(&book, job, &mut warnings)?,
        "pdf" => pdf::render(&book, job, &mut warnings)?,
        _ => preview.as_bytes().to_owned(),
    };
    if bytes.len() > MAX_BYTES {
        return Err("The finished book exceeds 32 MiB. Compile fewer chapters at once.".into());
    }
    let pdf = (request.format == "pdf").then(|| STANDARD.encode(&bytes));
    let token = Uuid::new_v4().to_string();
    let file = Artifact {
        token: token.clone(),
        created: Instant::now(),
        root: request.project_path,
        project: request.project_id,
        story: request.story_id,
        format: request.format,
        settings: before,
        sources,
        bytes,
    };
    file.verify(job)?;
    let mut files = REVIEWS.lock().map_err(|_| EXPIRED)?;
    files.push_back(Arc::new(file));
    prune(&mut files);
    Ok(Review {
        token,
        public_title: book.profile.title,
        styles,
        preview,
        pdf,
        warnings,
        words,
        chapters: request.chapters.len(),
    })
}

/// Reject names that would be ambiguous devices or invalid components on another desktop.
fn check_name(name: &str, format: &str) -> Result<(), String> {
    super::editable::portable_name(name)?;
    if name.starts_with('.') || !name.to_ascii_lowercase().ends_with(&format!(".{format}")) {
        return Err(format!("Choose a portable file name ending in .{format}."));
    }
    Ok(())
}

/// Serialize final checks against project saves and claim the token only after preflight.
pub fn publish(request: Destination, job: &Job) -> Result<Published, String> {
    let file = {
        let mut files = REVIEWS.lock().map_err(|_| EXPIRED)?;
        prune(&mut files);
        files
            .iter()
            .find(|f| {
                f.token == request.token
                    && f.project == request.project_id
                    && f.root == request.project_path
            })
            .cloned()
            .ok_or(EXPIRED)?
    };
    check_name(&request.name, &file.format)?;
    let root = Path::new(&file.root);
    let output = backup::destination(Path::new(&request.parent), &request.name)?;
    let (_, target) = backup::endpoints(root, &output)?;
    let _lock = SaveTransaction::begin(root)?;
    file.verify(job)?;
    {
        let mut files = REVIEWS.lock().map_err(|_| EXPIRED)?;
        let index = files.iter().position(|f| Arc::ptr_eq(f, &file)).ok_or(EXPIRED)?;
        files.remove(index);
    }
    job.check()?;
    write_new_atomic(&target, &file.bytes)?;
    Ok(Published { path: output.to_string_lossy().into_owned() })
}
