//! Exercise the registered desktop mutation boundaries against real synthetic workspaces.
use crate::{
    cmd::{
        world_store_calendar_configuration::update_calendar_configuration_checked as calendar,
        world_store_create_world_categories::{
            create_world_category_checked as add_category,
            save_world_categories_checked as categories,
        },
        world_store_create_world_entries::create_world_entry_checked as create,
        world_store_delete_world_entries::delete_world_entry_checked as delete,
    },
    models::{document_store_edit_manuscript_text::SaveGuard, project_workspace::ProjectWorkspace},
    services::project_store::project_lifecycle::{create_project, read_workspace},
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Build only the guard values returned by the original workspace projection.
fn guard(w: &ProjectWorkspace, version: &str) -> SaveGuard {
    SaveGuard {
        expected_project_id: Some(w.project_id.clone()),
        expected_root: Some(w.resolved_root.clone()),
        expected_disk_version: Some(version.into()),
        ..Default::default()
    }
}

/// Use the serialized request shape from the webview without inheriting native fields by mistake.
fn request<T: DeserializeOwned>(w: &ProjectWorkspace, mut body: Value) -> T {
    body["project_path"] = json!(w.root_path);
    serde_json::from_value(body).unwrap()
}

/// Use a single category so removing the final visible row is a meaningful corruption probe.
fn book() -> (tempfile::TempDir, ProjectWorkspace) {
    let temp = tempfile::tempdir().unwrap();
    let root = create_project(temp.path(), "Library").unwrap();
    let w = read_workspace(&root.path).unwrap();
    let saved=add_category(request(&w,json!({"name":"Place","plural_name":"Places","accent_color":"#d8a76f","icon_key":"map"})),
        guard(&w,&w.world_categories_version)).unwrap();
    (temp, saved.workspace)
}

/// Automatic first reads must not write defaults, while a stale update cannot erase extensions.
#[test]
fn calendar_absence_extensions_foreign_owner_and_stale_bytes() {
    let (_temp, w) = book();
    let file = Path::new(&w.root_path).join("calendar.json");
    fs::remove_file(&file).unwrap();
    let absent = read_workspace(&w.root_path).unwrap();
    assert!(!file.exists());
    let created = calendar(
        request(&w, json!({"calendar":{"present_year":15}})),
        guard(&absent, &absent.calendar_version),
    )
    .unwrap();
    assert_eq!(created.workspace.calendar.present_year, 15);
    assert!(file.is_file());
    let original = r#"{"present_year":104,"custom":{"enabled":true}}"#;
    fs::write(&file, original).unwrap();
    let change = || request(&w, json!({"calendar":{"present_year":201}}));
    assert!(calendar(change(), guard(&absent, &absent.calendar_version)).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    let current = read_workspace(&w.root_path).unwrap();
    let mut invalid = guard(&current, &current.calendar_version);
    invalid.expected_root = Some(current.root_path.clone() + "/other");
    assert!(calendar(change(), invalid).is_err());
    let saved = calendar(change(), guard(&current, &current.calendar_version)).unwrap();
    let raw: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(raw["custom"]["enabled"], true);
    assert_eq!(raw["present_year"], 201);
    assert_eq!(
        saved.workspace.calendar_version,
        read_workspace(&w.root_path).unwrap().calendar_version
    );
    fs::write(&file, "{").unwrap();
    assert!(calendar(change(), guard(&saved.workspace, &saved.workspace.calendar_version)).is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), "{");
}

/// No caller may use the latest bytes as implicit authority for an older category draft.
#[test]
fn category_duplicates_stale_category_and_creation_are_rejected() {
    let (_temp, w) = book();
    let file = Path::new(&w.root_path).join("world/categories.json");
    let original = fs::read_to_string(&file).unwrap();
    let mut row = json!(w.world_categories[0]);
    let save = |rows| {
        categories(request(&w, json!({"categories":rows})), guard(&w, &w.world_categories_version))
    };
    assert!(save(json!([row, row])).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    row["name"] = json!("Updated");
    let saved = save(json!([row])).unwrap();
    let edited = fs::read_to_string(&file).unwrap();
    assert!(save(json!([])).is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), edited);
    let input = || {
        request(&w, json!({"name":"Pier","status":"draft","summary":"","category_id":row["id"]}))
    };
    assert!(create(input(), guard(&w, &w.world_categories_version)).is_err());
    let mut wrong = guard(&w, &saved.workspace.world_categories_version);
    wrong.expected_project_id = Some("other".into());
    assert!(create(input(), wrong).is_err());
    assert!(read_workspace(&w.root_path).unwrap().world_entries.is_empty());
}

/// Unknown fields survive edits, yet an already ambiguous catalog cannot be silently collapsed.
#[test]
fn preserve_category_extensions_and_refuse_prior_duplicate_owners() {
    let (_temp, w) = book();
    let file = Path::new(&w.root_path).join("world/categories.json");
    let mut row = json!(w.world_categories[0]);
    row["extension"] = json!({"order":[1,3]});
    fs::write(&file, json!([row]).to_string()).unwrap();
    let current = read_workspace(&w.root_path).unwrap();
    let save = |owner: &ProjectWorkspace| {
        categories(
            request(&w, json!({"categories": w.world_categories})),
            guard(owner, &owner.world_categories_version),
        )
    };
    save(&current).unwrap();
    let bytes: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(bytes[0]["extension"], row["extension"]);
    let duplicate = json!([row, row]).to_string();
    fs::write(&file, &duplicate).unwrap();
    let ambiguous = read_workspace(&w.root_path).unwrap();
    assert!(save(&ambiguous).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), duplicate);
}

/// An omitted damaged descriptor cannot make its category appear safe to remove.
#[test]
fn partial_catalog_and_failed_workspace_projection_never_commit() {
    let (_temp, w) = book();
    let root = Path::new(&w.root_path);
    let bad = root.join("world/entries/bad.json");
    fs::write(&bad, "{").unwrap();
    assert!(categories(
        request(&w, json!({"categories":[]})),
        guard(&w, &w.world_categories_version)
    )
    .is_err());
    assert_eq!(read_workspace(root).unwrap().world_categories, w.world_categories);
    fs::remove_file(bad).unwrap();
    fs::write(root.join("calendar.json"), "{").unwrap();
    assert!(create(request(&w,json!({"name":"Pier","status":"draft","summary":"","category_id":w.world_categories[0].id})),
        guard(&w,&w.world_categories_version)).is_err());
    assert!(!root.join("world/entries/entry_pier.md").exists());
}

/// Fact changes are part of the destructive decision even when the title and notes match.
#[test]
fn checked_delete_compares_all_three_files_and_the_original_location() {
    let (_temp, w) = book();
    let entry=create(request(&w,json!({"name":"Pier","status":"draft","summary":"","category_id":w.world_categories[0].id})),
        guard(&w,&w.world_categories_version)).unwrap().entry;
    let root = Path::new(&w.root_path);
    let read =
        || super::edit_world_entries::tab::review_locked(root, &w.project_id, &entry.id).unwrap();
    let before = read();
    let facts = root.join(format!("world/entries/{}.facts.jsonl", entry.id));
    fs::write(&facts, "\n").unwrap();
    let target = || request(&w, json!({"entry_id":entry.id}));
    assert!(delete(target(), guard(&w, &before.disk_version)).is_err());
    let current = read();
    let mut wrong = guard(&w, &current.disk_version);
    wrong.expected_root = Some(w.root_path.clone() + "/other");
    assert!(delete(target(), wrong).is_err());
    assert!(facts.exists());
    assert!(!root.join("trash/retired.json").exists());
    let result = delete(target(), guard(&w, &current.disk_version)).unwrap();
    assert!(result.workspace.world_entries.is_empty());
    assert!(!facts.exists());
}
