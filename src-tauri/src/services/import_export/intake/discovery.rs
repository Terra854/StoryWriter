//! Enumerate regular local sources in stable order. Package inventories are untrusted and
//! may only identify Markdown files below their own folder, with no traversal or links.
use super::super::{
    editable::{Entry, Manifest},
    office::read_docx_with_headings,
};
use super::{key, notice, split, Job, Proposal, Request, Review};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

/// Bound both discovered file count and the aggregate read and conversion cost per review.
pub(crate) const MAX_FILES: usize = 2000;
pub(crate) const MAX_FILE: usize = 16 * 1024 * 1024;
pub(crate) const MAX_TOTAL: usize = 48 * 1024 * 1024;

/// Files carry original hashes until commit. No private source paths enter the receipt ledger.
pub(super) type Inventory = std::collections::BTreeMap<String, String>;

/// Another program can edit a source while a long import is committing earlier groups.
/// Check all contributors to this transaction immediately before preparing its journal.
pub(super) fn recheck(
    inventory: &Inventory,
    groups: &[super::Group],
    job: &Job,
) -> Result<(), String> {
    let paths: HashSet<_> = groups
        .iter()
        .flat_map(|g| &g.members)
        .flat_map(|member| member.paths.iter().map(String::as_str))
        .collect();
    for (path, expected) in inventory {
        let source = Path::new(path);
        if !paths.contains(path.as_str())
            && !source.file_name().is_some_and(|n| n == "manifest.json")
        {
            continue;
        }
        job.check()?;
        let changed = "An import source changed or became unavailable. Review again.";
        if !metadata(source)?.is_file() {
            return Err(changed.into());
        }
        let mut digest = Sha256::new();
        let mut file = File::open(source).map_err(|_| changed)?.take(MAX_TOTAL as u64 + 1);
        std::io::copy(&mut file, &mut digest).map_err(|_| changed)?;
        if format!("{:x}", digest.finalize()) != *expected {
            return Err(changed.into());
        }
    }
    Ok(())
}

/// Every raw source, including an inventory, contributes to the final review token.
struct Discovery<'a> {
    req: &'a Request,
    job: &'a Job,
    review: &'a mut Review,
    target: &'a str,
    visited: usize,
    proposed: usize,
    remaining: usize,
    output_budget: usize,
    inventory: Inventory,
}

/// Ensure both the review and the subsequent recheck observe actual ordered bytes.
pub(super) fn collect(
    req: &Request,
    job: &Job,
    review: &mut Review,
    target: &str,
) -> Result<Inventory, String> {
    let mut scan = Discovery {
        req,
        job,
        review,
        target,
        visited: 0,
        proposed: 0,
        remaining: MAX_TOTAL,
        output_budget: MAX_TOTAL,
        inventory: Inventory::new(),
    };
    for path in &req.source_paths {
        scan.visit(Path::new(path), 0)?;
    }
    Ok(scan.inventory)
}

/// Treat links, Windows junctions and devices as unsupported input, including package members.
fn metadata(path: &Path) -> Result<fs::Metadata, String> {
    let meta =
        fs::symlink_metadata(path).map_err(|e| format!("Cannot inspect this source. {e}"))?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err("Linked or redirected sources are skipped.".into());
        }
    }
    if meta.is_symlink() || !(meta.is_file() || meta.is_dir()) {
        return Err("Choose a regular file or folder without links.".into());
    }
    Ok(meta)
}

/// Reject traversal, absolute names, device streams and redirects before opening a member.
fn validate_path(relative: &str) -> Result<(), String> {
    if relative.contains(['\\', ':', '\0']) || !relative.to_ascii_lowercase().ends_with(".md") {
        return Err("Invalid editable package path.".into());
    }
    for name in relative.split('/') {
        if matches!(name, "" | "." | "..") || name.ends_with(['.', ' ']) {
            return Err("Editable package paths must stay inside their folder.".into());
        }
    }
    Ok(())
}

/// Only the selected import mode requires its members to be physically available.
fn member(parent: &Path, relative: &str) -> Result<PathBuf, String> {
    validate_path(relative)?;
    let mut path = parent.to_path_buf();
    for name in relative.split('/') {
        path.push(name);
        metadata(&path)?;
    }
    let canonical = path.canonicalize().map_err(|_| "Cannot resolve an editable member.")?;
    if !canonical
        .starts_with(parent.canonicalize().map_err(|_| "Cannot resolve the package folder.")?)
    {
        return Err("Editable member is outside its package.".into());
    }
    Ok(path)
}

/// Detect obvious local references for review. Import copies prose only and performs no fetches.
fn reference_warning(body: &str) -> bool {
    body.contains("](") || body.contains("][") || body.contains("<img ") || body.contains("<a ")
}

/// Keep a separately reviewable candidate summary without prepending it to authored notes.
fn summary(body: &str) -> String {
    body.lines()
        .map(str::trim)
        .find(|s| !s.is_empty() && !s.starts_with('#'))
        .unwrap_or("")
        .split(['.', '!', '?'])
        .next()
        .unwrap_or("")
        .chars()
        .take(180)
        .collect()
}

impl Discovery<'_> {
    /// A malformed item has its own notice. Cancellation and global limits stop the review.
    fn visit(&mut self, path: &Path, depth: usize) -> Result<(), String> {
        self.job.check()?;
        self.visited += 1;
        if self.visited > MAX_FILES || depth > 24 {
            return Err("Select a smaller folder. Import supports 2,000 files and folders and 24 levels per review.".into());
        }
        if self.visited % 16 == 1 {
            self.job.progress("Reviewing local sources", self.visited - 1, 0)?;
        }
        let inspected = metadata(path);
        let result = match inspected {
            Err(e) => Err(e),
            Ok(meta) if meta.is_dir() => {
                let inventory = path.join("manifest.json");
                match fs::symlink_metadata(&inventory) {
                    Ok(_) => self.package(&inventory),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => self.folder(path, depth),
                    Err(e) => Err(format!("Cannot check the folder inventory. {e}")),
                }
            }
            Ok(_) if path.file_name().is_some_and(|s| s == "manifest.json") => self.package(path),
            Ok(_) => self.loose(path),
        };
        self.job.check()?;
        if self.visited > MAX_FILES || depth > 24 || self.review.items.len() > MAX_FILES {
            return Err("Choose at most 2,000 files or sections.".into());
        }
        if let Err(reason) = result {
            self.review.skipped.push(notice(&path.to_string_lossy(), reason));
        }
        Ok(())
    }

    /// Bound enumeration before sorting. Unreadable children cannot silently disappear.
    fn folder(&mut self, path: &Path, depth: usize) -> Result<(), String> {
        let mut files = vec![];
        for entry in fs::read_dir(path).map_err(|e| format!("Cannot read this folder. {e}"))? {
            self.job.check()?;
            if files.len() + self.visited >= MAX_FILES {
                return Err("Choose a folder with fewer than 2,000 entries.".into());
            }
            files.push(entry.map_err(|e| format!("Cannot list an item. {e}"))?.path());
        }
        files.sort();
        if files.is_empty() {
            return Err("This folder is empty.".into());
        }
        for file in files {
            self.visit(&file, depth + 1)?;
        }
        Ok(())
    }

    /// Bound actual bytes read even if the source grows after initial metadata checks.
    fn read(&mut self, path: &Path) -> Result<(Vec<u8>, String), String> {
        self.read_limited(path, MAX_FILE)
    }

    /// Only explicitly split loose text can exceed the per-file limit. Both input
    /// and review totals stay bounded independently, including after a file grows.
    fn read_limited(&mut self, path: &Path, limit: usize) -> Result<(Vec<u8>, String), String> {
        let cap = limit.min(self.remaining);
        let meta = metadata(path)?;
        if !meta.is_file() || meta.len() > cap as u64 {
            return Err(if limit == MAX_FILE {
                "Expected a regular file up to 16 MiB within the 48 MiB batch limit. For larger loose Markdown or text, choose Split by size in manuscript import.".into()
            } else {
                "Import fewer files or split this source below the 48 MiB review limit.".into()
            });
        }
        let mut bytes = vec![];
        File::open(path)
            .and_then(|file| file.take(cap as u64 + 1).read_to_end(&mut bytes))
            .map_err(|e| format!("Cannot read this source. {e}"))?;
        if bytes.len() > cap {
            return Err("Source grew beyond the import size limit.".into());
        }
        self.remaining -= bytes.len();
        let digest = format!("{:x}", Sha256::digest(&bytes));
        let key = path.to_str().ok_or("Cannot display this source path as Unicode.")?.to_string();
        self.inventory.insert(key, digest.clone());
        Ok((bytes, digest))
    }

    /// Use the package's ordered titles and summaries verbatim. The body has no generated header.
    fn package(&mut self, path: &Path) -> Result<(), String> {
        let parent = path.parent().ok_or("Choose a package folder.")?;
        let (raw, _) = self.read(path)?;
        if serde_json::from_slice::<super::PartsIndex>(&raw)
            .is_ok_and(|index| index.format == "storywriter-editable-parts")
        {
            return Err(
                "Choose one numbered Part folder at a time, in order, to import this large export."
                    .into(),
            );
        }
        let data: Manifest = serde_json::from_slice(&raw).map_err(|_| {
            "Unrecognized package inventory. Choose the Markdown files individually."
        })?;
        if data.format != "storywriter-editable"
            || !matches!(data.version, 1 | 2)
            || data.files.is_empty()
            || data.files.len() > MAX_FILES
        {
            return Err("Unsupported, empty or oversized editable package.".into());
        }
        let mut paths = HashSet::new();
        for (i, entry) in data.files.iter().enumerate() {
            self.job.check()?;
            if entry.order != i + 1
                || !paths.insert(entry.path.to_lowercase())
                || entry.title.trim().is_empty()
                || entry.item_id.is_empty()
                || !matches!(entry.kind.as_str(), "manuscript" | "world_entry")
                || (entry.kind == "manuscript"
                    && entry.story_id.as_deref().is_none_or(str::is_empty))
            {
                return Err("Invalid package order, owner, title or repeated path.".into());
            }
            validate_path(&entry.path)?;
            if let Some(chunks) = &entry.chunks {
                if data.version != 2
                    || !(2..=4).contains(&chunks.files.len())
                    || chunks.files[0].path != entry.path
                {
                    return Err("Invalid editable chunk inventory.".into());
                }
                for (index, chunk) in chunks.files.iter().enumerate() {
                    validate_path(&chunk.path)?;
                    if !(1..=MAX_FILE).contains(&chunk.bytes)
                        || (index > 0 && !paths.insert(chunk.path.to_lowercase()))
                    {
                        return Err("Invalid chunk length or repeated path.".into());
                    }
                }
            } else if data.version == 2 {
                return Err("A chunked item has lost its inventory.".into());
            }
        }
        self.visited += paths.len();
        if self.visited > MAX_FILES {
            return Err("Choose a smaller package.".into());
        }
        for entry in data.files {
            self.job.check()?;
            if entry.kind != self.req.import_as {
                self.review.other_mode += 1;
                continue;
            }
            let label = parent.join(&entry.path);
            if let Err(reason) = self.package_item(parent, entry) {
                self.job.check()?;
                self.review.skipped.push(notice(&label.to_string_lossy(), reason));
            }
        }
        Ok(())
    }

    /// Assemble verified chunks into exactly one proposal. Every physical source also
    /// remains in the pre-commit hash check, including after a previous batch completed.
    fn package_item(&mut self, parent: &Path, entry: Entry) -> Result<(), String> {
        let file = member(parent, &entry.path)?;
        let mut sources = vec![];
        let mut warnings = vec![];
        let (raw, digest) = if let Some(chunks) = entry.chunks {
            let mut body = Vec::new();
            let mut complete = Sha256::new();
            for chunk in chunks.files {
                self.job.check()?;
                let path = member(parent, &chunk.path)
                    .map_err(|e| format!("Missing or unsafe chunk {}. {e}", chunk.path))?;
                let (bytes, hash) = self.read(&path)?;
                if hash != chunk.sha256
                    || bytes.len() != chunk.bytes
                    || std::str::from_utf8(&bytes).is_err()
                {
                    return Err(format!(
                        "Chunk {} has changed. Restore the complete export before importing.",
                        chunk.path
                    ));
                }
                complete.update(&bytes);
                body.extend_from_slice(&bytes);
                sources.push(path.to_string_lossy().into_owned());
            }
            let hash = format!("{:x}", complete.finalize());
            if hash != chunks.sha256 {
                return Err(
                    "Incomplete or reordered chunks. Restore the complete export before importing."
                        .into(),
                );
            }
            warnings.push(format!(
                "Reassembled {} verified Markdown chunks as one item.",
                sources.len()
            ));
            (body, hash)
        } else {
            sources.push(file.to_string_lossy().into_owned());
            self.read(&file)?
        };
        let body = std::str::from_utf8(&raw).map_err(|_| "Package text must be UTF-8.")?;
        if self.req.split != "file" {
            warnings.push(
                "Package boundaries are preserved. Choose a loose file for custom splits.".into(),
            );
        }
        let summary = entry.summary.unwrap_or_default();
        let version = key(&[&digest, &entry.title, &summary]);
        self.push(&file, &version, 0, entry.title, body, summary, warnings)?;
        self.review.items.last_mut().expect("pushed item").contributors = sources;
        Ok(())
    }

    /// Preserve line endings and whitespace. Only Markdown and converted DOCX imply a title.
    fn loose(&mut self, path: &Path) -> Result<(), String> {
        let ext = path.extension().and_then(|p| p.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(), "md" | "markdown" | "txt" | "docx") {
            return Err("Choose Markdown, UTF-8 text, DOCX or an editable package.".into());
        }
        let (raw, digest) = if self.req.split == "bounded" {
            if ext == "docx" {
                return Err("Choose file or heading mode for DOCX.".into());
            }
            self.read_limited(path, MAX_TOTAL)?
        } else {
            self.read(path)?
        };
        let mut warnings = vec![];
        let mut word_headings = None;
        let text = if ext == "docx" {
            let (text, headings) = read_docx_with_headings(&raw, &mut warnings)?;
            word_headings = Some(headings);
            text
        } else {
            if raw.starts_with(&[0xff, 0xfe]) || raw.starts_with(&[0xfe, 0xff]) {
                return Err("UTF-16 text must be converted to UTF-8 before import.".into());
            }
            let text = std::str::from_utf8(&raw)
                .map_err(|_| "Invalid UTF-8. Save the file as UTF-8 and retry.")?;
            text.strip_prefix('\u{feff}').unwrap_or(text).to_owned()
        };
        if text.trim().is_empty() {
            return Err("Import source file was empty.".into());
        }
        if text.contains('\0') {
            return Err("This source contains binary data. Choose a text document.".into());
        }
        let base = path
            .file_stem()
            .and_then(|p| p.to_str())
            .unwrap_or("Untitled")
            .replace(['_', '-'], " ");
        let parts = split::parts(
            self.req,
            &text,
            &base,
            ext != "txt",
            word_headings.as_ref(),
            &mut warnings,
        )?;
        // Reject the entire source if even one part would exceed the review budget.
        if self.req.split == "bounded"
            && parts
                .iter()
                .map(|(title, body)| {
                    title.len()
                        + body.len()
                        + path.as_os_str().len()
                        + warnings.iter().map(String::len).sum::<usize>()
                        + 256
                })
                .sum::<usize>()
                > self.output_budget
        {
            return Err("The complete document and its review information exceed 48 MiB. Split it into smaller files first.".into());
        }
        if self.proposed + parts.len() > MAX_FILES {
            return Err(format!("All {} sections in this source were skipped. Select at most 2,000 items in one review.", parts.len()));
        }
        for (i, (title, body)) in parts.into_iter().enumerate() {
            self.job.check()?;
            let summary =
                if self.req.import_as == "world_entry" { summary(body) } else { String::new() };
            // An invalid section cannot silently suppress every later, valid chapter.
            if let Err(reason) = self.push(path, &digest, i, title, body, summary, warnings.clone())
            {
                self.review
                    .skipped
                    .push(notice(&path.to_string_lossy(), format!("Section {}. {reason}", i + 1)));
            }
        }
        Ok(())
    }

    /// Digest source identity and version separately from the displayed title. Only an explicit
    /// duplicate decision can authorise a repeated path or equivalent bytes in this destination.
    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        path: &Path,
        digest: &str,
        index: usize,
        title: String,
        body: &str,
        summary: String,
        mut warnings: Vec<String>,
    ) -> Result<(), String> {
        self.proposed += 1;
        if self.proposed > MAX_FILES {
            return Err("Review supports at most 2,000 items.".into());
        }
        if body.contains('\0')
            || title.contains(['\0', '\n', '\r'])
            || title.len() > 16_384
            || title.trim().is_empty()
        {
            return Err("Invalid text or title. Use a single non-empty heading up to 16 KB.".into());
        }
        if body.trim().is_empty() {
            warnings.push("This item has a title but no visible prose.".into());
        }
        if reference_warning(body) {
            warnings.push(
                "Links are preserved as text. Linked files and images will not be copied.".into(),
            );
        }
        let path_text = path.to_str().ok_or("Cannot display this filename as Unicode.")?;
        let cost = title.len()
            + body.len()
            + summary.len()
            + path_text.len()
            + warnings.iter().map(String::len).sum::<usize>();
        self.output_budget = self
            .output_budget
            .checked_sub(cost)
            .ok_or("Review text exceeds 48 MiB. Import fewer files.")?;

        let canonical = path.canonicalize().map_err(|_| "Source no longer available.")?;
        let equivalent = key(&[
            &self.req.project_id,
            &self.req.import_as,
            self.target,
            digest,
            &index.to_string(),
            body,
        ]);
        let receipt = key(&[&canonical.to_string_lossy(), &equivalent]);
        let id = key(&[&receipt, &self.review.items.len().to_string()]);
        let identity = super::recovery::Identity::new(
            &[&self.req.project_id, &self.req.import_as, self.target],
            &canonical.to_string_lossy(),
            &title,
            body,
            &summary,
        );
        self.review.items.push(Proposal {
            identity,
            changed: false,
            contributors: vec![path_text.into()],
            id,
            source_path: path_text.into(),
            title,
            body: body.into(),
            summary,
            duplicate: false,
            committed: false,
            warnings,
            receipt,
            equivalent,
        });
        Ok(())
    }
}
