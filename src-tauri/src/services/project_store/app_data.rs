//! Resolve per-user desktop storage consistently across shell and packaged launches.
//! Existing profiles remain in place. A temporary folder is never a migration source.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Missing per-user paths cannot be replaced by shared or temporary storage.
const UNAVAILABLE: &str = "Cannot locate private StoryWriter storage. Check your account folders or set STORYWRITER_APP_DATA_DIR to a trusted absolute path and restart.";
/// Keep both durable candidates intact until an author chooses one.
const CONFLICT: &str = "Multiple StoryWriter profiles were found. Keep both copies. Set STORYWRITER_APP_DATA_DIR to the trusted .storywriter folder and restart.";
/// A failed inspection is different from a genuinely new profile.
const INACCESSIBLE: &str = "Cannot verify the .storywriter profile. Check its permissions and linked folders or choose a trusted STORYWRITER_APP_DATA_DIR, then retry.";

/// A known temporary installation can affect first-run safeguards, never the chosen path.
#[derive(Debug)]
pub(crate) struct Profile {
    pub root: PathBuf,
    pub earlier_temporary: bool,
}

impl Profile {
    /// Operator-selected and isolated test directories need no lookup of other users' state.
    pub(crate) fn explicit(path: impl AsRef<Path>) -> Self {
        Self { root: path.as_ref().to_owned(), earlier_temporary: false }
    }
}

/// Empty overrides mean normal desktop behavior. A relative one must never resolve under
/// the install directory, the current project or a launcher-specific working directory.
fn checked_override(path: Option<PathBuf>) -> Result<Option<PathBuf>, String> {
    let Some(path) = path
        .filter(|p| !p.as_os_str().is_empty() && !p.to_str().is_some_and(|s| s.trim().is_empty()))
    else {
        return Ok(None);
    };
    if !path.is_absolute() {
        return Err(UNAVAILABLE.into());
    }
    Ok(Some(path))
}

/// Backup schedules, Save All receipts and interrupted exports keep their Tauri-local
/// default. All native consumers agree on what constitutes an explicit override.
pub(crate) fn override_path() -> Result<Option<PathBuf>, String> {
    checked_override(env::var_os("STORYWRITER_APP_DATA_DIR").map(PathBuf::from))
}

/// Candidate locations are supplied explicitly in tests, without changing process variables.
struct Locations {
    local: Option<PathBuf>,
    home: Option<PathBuf>,
    user: Option<PathBuf>,
    temporary: PathBuf,
}

impl Locations {
    /// Use OS strings throughout. A non-Unicode home directory is still a usable home.
    fn desktop() -> Self {
        let read = |name| env::var_os(name).map(PathBuf::from);
        Self {
            local: read("LOCALAPPDATA"),
            home: read("HOME"),
            user: read("USERPROFILE"),
            temporary: env::temp_dir().join("storywriter"),
        }
    }

    /// A Windows shortcut can omit HOME. Check both the shell's original home and the
    /// account home before choosing a fresh persistent location. An empty recovery-only
    /// directory is deliberately not evidence of an established settings profile.
    fn profile(&self) -> Result<Profile, String> {
        let mut established: Option<(PathBuf, PathBuf)> = None;
        let mut preferred = None;
        for base in [&self.local, &self.home, &self.user].into_iter().flatten() {
            if !base.is_absolute() {
                continue;
            }
            let root = base.join(".storywriter");
            preferred.get_or_insert_with(|| root.clone());
            if !has_profile(&root)? {
                continue;
            }
            let canonical = fs::canonicalize(&root).map_err(|_| INACCESSIBLE)?;
            if let Some((_, existing)) = &established {
                if *existing != canonical {
                    return Err(CONFLICT.into());
                }
            } else {
                established = Some((root, canonical));
            }
        }
        let root = established.map(|(path, _)| path).or(preferred).ok_or(UNAVAILABLE)?;
        // Only inspect file metadata. Never deserialize, migrate or erase anything from
        // the old fallback, including API keys or a previous diagnostic capture.
        let earlier_temporary =
            !root.join("settings.json").try_exists().map_err(|_| INACCESSIBLE)?
                && has_profile(&self.temporary).unwrap_or(true);
        Ok(Profile { root, earlier_temporary })
    }

    /// Recovery predates the profile change and intentionally has its own priority.
    /// A profile ambiguity must never disable checkpoints for an open manuscript.
    fn drafts(&self) -> Result<PathBuf, String> {
        [&self.local, &self.home, &self.user]
            .into_iter()
            .flatten()
            .find(|base| base.is_absolute())
            .map(|base| base.join(".storywriter/editor-recovery"))
            .ok_or_else(|| UNAVAILABLE.into())
    }
}

/// Do not treat unreadable or redirected profiles as absent and fall back to defaults.
fn exists(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_symlink() => Err(INACCESSIBLE.into()),
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err(INACCESSIBLE.into()),
    }
}

/// Recognize an established profile without opening settings, credentials or recent work.
fn has_profile(root: &Path) -> Result<bool, String> {
    if !exists(root)? {
        return Ok(false);
    }
    let settings = exists(&root.join("settings.json"))?;
    let recent = exists(&root.join("recent-projects.json"))?;
    let ai = root.join("ai");
    let models = exists(&ai)? && exists(&ai.join("model-profiles.json"))?;
    Ok(settings || recent || models)
}

/// Resolve before any native preference, profile, recent-history or capture operation.
pub(crate) fn profile() -> Result<Profile, String> {
    profile_from(override_path()?, Locations::desktop)
}

/// An explicitly isolated root should not even probe the account or temporary folders.
fn profile_from(
    override_root: Option<PathBuf>,
    locations: impl FnOnce() -> Locations,
) -> Result<Profile, String> {
    match override_root {
        Some(path) => Ok(Profile::explicit(path)),
        None => locations().profile(),
    }
}

/// Keep the exact historical override suffix so previous recovery records remain visible.
pub(crate) fn draft_directory() -> Result<PathBuf, String> {
    drafts_from(override_path()?, Locations::desktop)
}

/// Retain the pre-existing isolation convention even for synthetic profiles.
fn drafts_from(
    override_root: Option<PathBuf>,
    locations: impl FnOnce() -> Locations,
) -> Result<PathBuf, String> {
    match override_root {
        Some(path) => Ok(path.join(".storywriter/editor-recovery")),
        None => locations().drafts(),
    }
}

#[cfg(test)]
mod tests;
