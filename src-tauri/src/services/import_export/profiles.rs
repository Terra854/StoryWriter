//! Optional publication choices belong to a single story. Opening a book never writes defaults.
use super::{Layout, Profile};
use crate::services::{
    document_store::scenes::verify_story,
    project_store::atomic_write::{check_version, disk_version, read_optional, SaveTransaction},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

/// Identify the expected owner independently of the active editor tab.
#[derive(Deserialize)]
pub struct Owner {
    pub project_path: String,
    pub project_id: String,
    pub story_id: String,
}

/// Changing settings is explicit and requires the version read by the form.
#[derive(Deserialize)]
pub struct Change {
    #[serde(flatten)]
    pub owner: Owner,
    pub profile: Profile,
    pub version: String,
}

/// An absent file has a distinct version so concurrent first saves cannot clobber one another.
#[derive(Serialize, Debug)]
pub struct Saved {
    pub profile: Profile,
    pub version: String,
}

/// Bound inputs before computing typography or allocating pages.
fn layout(value: &Layout) -> Result<(), String> {
    if !matches!(value.numbering.as_str(), "arabic" | "roman" | "none")
        || !matches!(value.page_size.as_str(), "letter" | "book" | "a4")
        || !(1..=9999).contains(&value.start)
        || !(9..=24).contains(&value.font_size)
        || value.spacing > 36
        || value.separator.chars().count() > 80
        || value.separator.chars().any(char::is_control)
    {
        return Err(
            "Check the page size, chapter numbering, font size, scene separator and spacing."
                .into(),
        );
    }
    Ok(())
}

/// Validate both persisted presets and a one-off publication. Private paths have no fields here.
pub(super) fn validate(profile: &Profile) -> Result<(), String> {
    layout(&profile.layout)?;
    let mut tags = profile.language.split('-');
    let language = tags.next().unwrap_or_default();
    if !(2..=8).contains(&language.len())
        || !language.bytes().all(|c| c.is_ascii_alphabetic())
        || tags.any(|part| {
            part.is_empty() || part.len() > 8 || !part.bytes().all(|c| c.is_ascii_alphanumeric())
        })
    {
        return Err("Use a language tag such as en, en-GB or fr.".into());
    }
    if [&profile.title, &profile.byline, &profile.rights]
        .iter()
        .any(|s| s.chars().count() > 500 || s.chars().any(char::is_control))
        || [&profile.front, &profile.back, &profile.dedication].iter().any(|s| {
            s.len() > 256 * 1024 || s.chars().any(|c| c.is_control() && !c.is_whitespace())
        })
    {
        return Err(
            "Shorten the publication details and remove unsupported control characters.".into()
        );
    }
    let mut names = HashSet::new();
    if profile.presets.len() > 50 {
        return Err("Keep up to 50 layout presets per story.".into());
    }
    for preset in &profile.presets {
        if preset.name.trim().is_empty()
            || preset.name.chars().count() > 80
            || !names.insert(preset.name.trim().to_lowercase())
        {
            return Err("Give each layout a distinct name of up to 80 characters.".into());
        }
        layout(&preset.layout)?;
    }
    Ok(())
}

/// Prevent an optional profile from leading out of the selected story.
pub(super) fn current(
    root: &Path,
    project: &str,
    story: &str,
) -> Result<(PathBuf, Option<String>), String> {
    verify_story(root, project, story)?;
    let path = root.join("stories").join(story).join("publication.json");
    if path.is_symlink()
        || fs::metadata(&path).is_ok_and(|m| !m.is_file() || m.len() > 2 * 1024 * 1024)
    {
        return Err("The publication settings are linked, invalid or too large.".into());
    }
    Ok((path.clone(), read_optional(&path)?))
}

/// Only the story title is suggested. The byline is never inferred from a computer account.
pub fn load(owner: Owner) -> Result<Saved, String> {
    let root = Path::new(&owner.project_path);
    let (path, raw) = current(root, &owner.project_id, &owner.story_id)?;
    let profile = if let Some(data) = &raw {
        serde_json::from_str(data).map_err(|_| {
            "Cannot read publication settings. Check publication.json before saving."
        })?
    } else {
        let story: crate::models::story::Story = serde_json::from_slice(
            &fs::read(path.with_file_name("story.json")).map_err(|_| "Cannot read story.")?,
        )
        .map_err(|_| "Cannot read story details.")?;
        Profile { title: story.name, language: "en".into(), ..Default::default() }
    };
    validate(&profile)?;
    Ok(Saved { profile, version: disk_version(&[raw.as_deref()]) })
}

/// Store choices with the existing recovery journal under the project write lock.
pub fn save(change: Change) -> Result<Saved, String> {
    validate(&change.profile)?;
    let owner = change.owner;
    let root = Path::new(&owner.project_path);
    verify_story(root, &owner.project_id, &owner.story_id)?;
    let mut tx = SaveTransaction::begin(root)?;
    let (path, raw) = current(root, &owner.project_id, &owner.story_id)?;
    check_version(Some(&change.version), &disk_version(&[raw.as_deref()]))?;
    let text = serde_json::to_string_pretty(&change.profile).map_err(|e| e.to_string())? + "\n";
    if text.len() > 2 * 1024 * 1024 {
        return Err("Publication settings are too large.".into());
    }
    let version = disk_version(&[Some(&text)]);
    tx.stage(&path, raw, text)?;
    tx.commit()?;
    Ok(Saved { profile: change.profile, version })
}
