//! Synthetic shell, desktop and upgrade locations. Never probe the developer's real profile.
use super::*;
use crate::services::project_store::recent_projects::{
    list_recent_projects, remove_recent_project,
};

/// Distinct private locations model the environment supplied by a GUI launcher.
fn desktop(base: &Path) -> Locations {
    Locations {
        local: Some(base.join("Local AppData 🌙")),
        home: None,
        user: Some(base.join("User Profile")),
        temporary: base.join("Temporary/storywriter"),
    }
}

/// A shortcut without HOME never uses TEMP or a relative current-directory fallback.
#[test]
fn durable_desktop_with_no_home_or_override() {
    let fixture = tempfile::tempdir().unwrap();
    let mut dirs = desktop(fixture.path());
    let local = dirs.local.clone().unwrap().join(".storywriter");
    assert_eq!(dirs.profile().unwrap().root, local);
    assert_eq!(dirs.drafts().unwrap(), local.join("editor-recovery"));
    dirs.local = None;
    assert_eq!(dirs.profile().unwrap().root, dirs.user.clone().unwrap().join(".storywriter"));
    dirs.user = None;
    dirs.home = Some(".".into());
    assert!(dirs.profile().is_err());
    assert!(dirs.drafts().is_err());
    assert!(!dirs.temporary.exists());
}

/// Operator/test profiles retain the exact historic nesting and never consult personal state.
#[test]
fn empty_override_is_ignored_and_absolute_override_is_isolated() {
    let fixture = tempfile::tempdir().unwrap();
    for empty in ["", " "] {
        let root = checked_override(Some(empty.into())).unwrap();
        assert!(root.is_none());
        assert_eq!(
            profile_from(root, || desktop(fixture.path())).unwrap().root,
            fixture.path().join("Local AppData 🌙/.storywriter")
        );
    }
    assert!(checked_override(Some("relative".into())).is_err());
    let root = checked_override(Some(fixture.path().to_owned())).unwrap();
    assert_eq!(profile_from(root.clone(), || panic!("not isolated")).unwrap().root, fixture.path());
    assert_eq!(
        drafts_from(root, || panic!("not isolated")).unwrap(),
        fixture.path().join(".storywriter/editor-recovery")
    );
}

/// The same profile survives a change from the shell environment to a Start menu launch.
/// A recovery-only directory must not compete with a real legacy preferences folder.
#[test]
fn preserves_existing_account_profile_and_independent_drafts() {
    let fixture = tempfile::tempdir().unwrap();
    let mut dirs = desktop(fixture.path());
    let root = dirs.user.clone().unwrap().join(".storywriter");
    let draft = dirs.drafts().unwrap();
    fs::create_dir_all(&draft).unwrap();
    fs::create_dir_all(root.join("ai")).unwrap();
    let file = root.join("ai/model-profiles.json");
    fs::write(&file, b"legacy binding").unwrap();
    dirs.home = dirs.user.clone();
    assert_eq!(dirs.profile().unwrap().root, root);
    dirs.home = None;
    assert_eq!(dirs.profile().unwrap().root, root);
    assert_eq!(dirs.drafts().unwrap(), draft);
    assert_eq!(fs::read(file).unwrap(), b"legacy binding");
}

/// Multiple durable stores must not be merged, overwritten or silently shadowed.
#[test]
fn competing_profiles_block_resolution_without_touching_either_copy() {
    let fixture = tempfile::tempdir().unwrap();
    let mut dirs = desktop(fixture.path());
    dirs.home = Some(fixture.path().join("Custom home"));
    let local = dirs.local.clone().unwrap().join(".storywriter");
    let home = dirs.home.clone().unwrap().join(".storywriter");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join("settings.json"), b"first").unwrap();
    assert_eq!(dirs.profile().unwrap().root, home);
    fs::create_dir_all(&local).unwrap();
    fs::write(local.join("recent-projects.json"), b"second").unwrap();
    assert_eq!(dirs.profile().unwrap_err(), CONFLICT);
    assert_eq!(fs::read(home.join("settings.json")).unwrap(), b"first");
    assert_eq!(fs::read(local.join("recent-projects.json")).unwrap(), b"second");
    assert_eq!(dirs.drafts().unwrap(), local.join("editor-recovery"));
}

/// Old temporary data can signal a potentially unsafe reset but is never adopted or purged.
#[test]
fn temporary_settings_and_credentials_are_not_imported() {
    let fixture = tempfile::tempdir().unwrap();
    let dirs = desktop(fixture.path());
    fs::create_dir_all(dirs.temporary.join("ai")).unwrap();
    let old = dirs.temporary.join("ai/model-profiles.json");
    fs::write(&old, b"untrusted credentials").unwrap();
    let profile = dirs.profile().unwrap();
    assert!(profile.earlier_temporary);
    assert!(!profile.root.exists());
    fs::create_dir_all(&profile.root).unwrap();
    fs::write(profile.root.join("settings.json"), b"trusted").unwrap();
    assert!(!dirs.profile().unwrap().earlier_temporary);
    assert_eq!(fs::read(old).unwrap(), b"untrusted credentials");
    assert!(!profile.root.join("ai").exists());
}

/// An invalid history must not masquerade as an empty library or be rewritten by Remove.
#[test]
fn unreadable_recent_history_remains_available_for_repair() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    let file = root.join("recent-projects.json");
    fs::write(&file, b"{broken").unwrap();
    assert!(list_recent_projects(root).is_err());
    assert!(remove_recent_project(root, root.join("an author project")).is_err());
    assert_eq!(fs::read(file).unwrap(), b"{broken");
}
