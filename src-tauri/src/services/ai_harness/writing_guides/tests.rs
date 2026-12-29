//! Exercise real local project ownership, journaled edits, restored guides and scoped examples.
use super::*;
use crate::services::project_store::{
    backup::{create_backup, restore_backup},
    project_lifecycle::{create_project, read_workspace, save_document},
};
use serde_json::json;
use std::fs;

/// Mirror the command payload to exercise strict renderer contracts.
fn owner(workspace: &ProjectWorkspace) -> Value {
    json!({"project_path":workspace.root_path,"project_id":workspace.project_id,
        "resolved_root":workspace.resolved_root})
}

/// Read an isolated project's guide library through the guarded entry point.
fn library(workspace: &ProjectWorkspace) -> Result<Saved, String> {
    load(serde_json::from_value(owner(workspace)).unwrap())
}

/// Use the version that was displayed, including when the file did not exist.
fn apply(workspace: &ProjectWorkspace, current: &Saved, change: Value) -> Result<Saved, String> {
    save(
        serde_json::from_value(
            json!({"owner":owner(workspace),"version":current.version,"change":change}),
        )
        .unwrap(),
    )
}

/// Insert an author direction without relying on client-assigned IDs or timestamps.
fn add(kind: &str, name: &str, instructions: &str) -> Value {
    json!({"action":"save","guide":{"id":"","kind":kind,"name":name,"instructions":instructions}})
}

/// One project cannot adopt another's guidance or stale form. Removal is deliberate.
#[test]
fn guarded_updates_preserve_other_entries_and_isolate_projects() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let first = create_project(temp.path(), "One")?;
    let second = create_project(temp.path(), "Two")?;
    let ws = read_workspace(Path::new(&first.path))?;
    let other = read_workspace(Path::new(&second.path))?;
    let path = Path::new(&first.path).join("ai/writing-guides.json");
    let empty = library(&ws)?;
    assert!(!path.exists());
    let one = apply(&ws, &empty, add("style", "Style", "Use short paragraphs."))?;
    assert!(apply(&ws, &empty, add("preset", "Wrong", "Overwrite.")).is_err());
    assert!(apply(&ws, &one, add("voice", "Voice", "Clipped.")).is_err());
    let two = apply(&ws, &one, add("narrator", "Narration", "First person."))?;
    let mut changed = two.guides[1].clone();
    changed.instructions = "Third person.".into();
    let updated = apply(&ws, &two, json!({"action":"save","guide":changed}))?;
    assert_eq!(updated.guides[1].instructions, "Third person.");
    let removed = apply(&ws, &updated, json!({"action":"delete","id":updated.guides[0].id}))?;
    assert_eq!(removed.guides.len(), 1);
    assert_eq!(removed.guides[0].id, changed.id);
    let mut impostor = owner(&ws);
    impostor["resolved_root"] = json!(other.resolved_root);
    assert!(load(serde_json::from_value(impostor).unwrap()).is_err());
    assert!(library(&other)?.guides.is_empty());
    fs::create_dir_all(Path::new(&second.path).join("ai")).unwrap();
    fs::copy(&path, Path::new(&second.path).join("ai/writing-guides.json")).unwrap();
    assert!(library(&other).is_err());
    fs::write(&path, "{broken").unwrap();
    assert!(library(&ws).is_err());
    assert!(apply(&ws, &removed, add("style", "New", "No rewrite.")).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "{broken");
    // An unselected library is never consulted, even when manually damaged.
    assert!(resolve(
        Path::new(&first.path),
        &ws,
        &Scope::default(),
        &Sources::new(),
        &Value::Null
    )?
    .is_empty());
    Ok(())
}

/// No private neighbor or unselected guide leaks through the approved output. Both unsaved
/// and on-disk changes must block a previously reviewed quotation, including after restore.
#[test]
fn only_the_exact_reviewed_passage_survives_scope_and_freshness_checks() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Quotes")?;
    let root = Path::new(&project.path);
    let body = "Hidden\r\n😀Hello\r\nHidden";
    save_document(root, "story-main", "chapter-1", body)?;
    let ws = read_workspace(root)?;
    let source = json!({"story_id":"story-main","document_id":"chapter-1",
        "disk_version":Chapter::load(root,"story-main","chapter-1")?.version(),"start":7,"end":14});
    let private = apply(&ws, &library(&ws)?, add("constraint", "Future", "Secret plan"))?;
    let mut create = add("passage", "Delivery", "");
    create["guide"]["reference"] = source;
    let mut invalid = create.clone();
    invalid["guide"]["reference"]["start"] = json!(8);
    assert!(apply(&ws, &private, invalid).is_err());
    let local = apply(&ws, &private, create.clone())?;
    assert_eq!(local.examples[&local.guides[1].id], "😀Hello");
    assert!(!fs::read_to_string(root.join("ai/writing-guides.json")).unwrap().contains("Hello"));
    let backup = temp.path().join("Backup");
    let restored = temp.path().join("Restored");
    create_backup(root, &backup)?;
    restore_backup(&backup, &restored)?;
    let reopened = library(&read_workspace(&restored)?)?;
    assert_eq!(reopened.version, local.version);
    assert_eq!(reopened.examples, local.examples);
    let selected = Scope {
        writing_guides: Some(GuideSelection {
            version: local.version.clone(),
            ids: vec![local.guides[1].id.clone()],
        }),
        ..Default::default()
    };
    let allowed = Sources::from([("story-main".to_string(), "chapter-1".to_string())]);
    let mut input = json!({"loaded_document":{"story_id":"story-main","document_id":"chapter-1",
        "title":ws.documents[0].title,"content":body}});
    let actual = resolve(root, &ws, &selected, &allowed, &input)?;
    assert_eq!(actual, "Example passage — Delivery\nQuoted example, for style only:\n😀Hello");
    let error = resolve(root, &ws, &selected, &Sources::new(), &input).unwrap_err();
    assert_eq!(blocker(&error), OUTSIDE);
    assert!(!blocker("private path or quote").contains("private"));
    let mut strict = selected.clone();
    strict.strict_scene = true;
    strict.temporal = Some(crate::models::story_memory::ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(1),
        ..Default::default()
    });
    assert!(resolve(root, &ws, &strict, &allowed, &input).is_err());
    input["loaded_document"]["content"] = json!("Unpublished draft");
    assert!(resolve(root, &ws, &selected, &allowed, &input).is_err());
    input["loaded_document"]["content"] = json!(body);
    save_document(root, "story-main", "chapter-1", "Hidden\r\n😀Hallo\r\nHidden")?;
    assert!(resolve(root, &ws, &selected, &allowed, &input).is_err());
    assert!(library(&ws)?.examples.is_empty());
    assert!(apply(&ws, &local, create).is_err());
    Ok(())
}

/// An edit invalidates the whole approved selection, even when names and IDs survive.
#[test]
fn author_directions_are_explicit_ordered_and_version_bound() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Voices")?;
    let root = Path::new(&project.path);
    let ws = read_workspace(root)?;
    let mut voice = add("voice", "Dock", "Clipped.");
    voice["guide"]["subject"] = json!("Ada");
    let first = apply(&ws, &library(&ws)?, voice)?;
    let saved = apply(&ws, &first, add("preset", "Opening", "Start in motion."))?;
    let mut scope = Scope {
        writing_guides: Some(GuideSelection {
            version: saved.version.clone(),
            ids: vec![saved.guides[1].id.clone(), saved.guides[0].id.clone()],
        }),
        ..Default::default()
    };
    let render = |scope: &Scope| resolve(root, &ws, scope, &Sources::new(), &Value::Null);
    assert_eq!(
        render(&scope)?,
        "Writing preset — Opening\nStart in motion.\n\nCharacter dialogue — Dock (Ada)\nClipped."
    );
    scope.writing_guides.as_mut().unwrap().ids.push(saved.guides[0].id.clone());
    assert!(render(&scope).is_err());
    scope.writing_guides.as_mut().unwrap().ids.pop();
    apply(&ws, &saved, add("style", "Another", "Private."))?;
    assert!(render(&scope).is_err());
    Ok(())
}
