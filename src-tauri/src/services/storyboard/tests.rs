//! Exercise real saved files and reviewed operations, including stale chronology and copied IDs.
use super::*;
use crate::services::{
    document_store::scene_history::review, project_store::project_lifecycle::create_project,
};

const STORY: &str = "story-main";
const ID: &str = "chapter-1";

/// Run the exact preview then commit route used by the planning workspace.
fn change(root: &Path, project: &str, action: Value) -> Result<(), String> {
    let board = read_locked(root, project, STORY)?;
    let req = json!({"project":project,"resolvedRoot":root.canonicalize().unwrap(),"story":STORY,
        "guards":[{"id":ID,"version":board.chapters[0].version}],"action":action});
    let preview = review(root, &req, None)?;
    review(root, &req, preview["token"].as_str())?;
    Ok(())
}

/// Byte-identical scene assignment after an undo is a new author decision. Neither the original
/// approval, a sibling preview nor a failed approval can bring the previous identity back.
#[test]
fn fresh_review_after_undo_mints_a_new_scene_and_rejects_stale_and_replayed_tokens(
) -> Result<(), String> {
    use crate::services::document_store::scene_history::history_page;
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "New owner")?;
    let root = Path::new(&p.path);
    let project = &p.id.to_string();
    let body = manuscript_metadata_path(root, STORY, ID)?.with_extension("md");
    fs::write(&body, "A promise").unwrap();
    let version = read_locked(root, project, STORY)?.chapters[0].version.clone();
    let req = json!({"project":project, "story":STORY, "guards":[{"id":ID,"version":version}],
        "action":{"kind":"plan","index":0,"plan":{"title":"Promise"}}});
    let first = review(root, &req, None)?;
    let sibling = review(root, &req, None)?;
    let first_id = first["changes"][0]["records"][0]["id"].as_str().unwrap();
    assert_ne!(first["token"], sibling["token"]);
    assert_ne!(sibling["changes"][0]["records"][0]["id"], first_id);
    review(root, &req, first["token"].as_str())?;
    check_scene_links(root, project, STORY, false, &[(ID, first_id)])?;
    let history = history_page(root, project, STORY, 0)?;
    change(root, project, json!({"kind":"undo","group":history["history"][0]["id"]}))?;
    assert_eq!(read_locked(root, project, STORY)?.chapters[0].version, version);
    for prior in [first["token"].as_str(), sibling["token"].as_str()] {
        assert!(review(root, &req, prior).is_err());
    }
    let stale = review(root, &req, None)?;
    fs::write(&body, "Changed").unwrap();
    assert!(review(root, &req, stale["token"].as_str()).is_err());
    fs::write(&body, "A promise").unwrap();
    assert!(review(root, &req, stale["token"].as_str()).is_err());
    let fresh = review(root, &req, None)?;
    review(root, &req, fresh["token"].as_str())?;
    let new_id = fresh["changes"][0]["records"][0]["id"].as_str().unwrap();
    assert_ne!(first_id, new_id);
    check_scene_links(root, project, STORY, false, &[(ID, new_id)])?;
    assert!(check_scene_links(root, project, STORY, false, &[(ID, first_id)]).is_err());
    Ok(())
}

/// Unsaved planning and title lookalikes must never assign prose, leak notes or expose excerpts.
#[test]
fn links_follow_reviewed_moves_and_unwritten_plans_do_not_prove_reader_disclosure(
) -> Result<(), String> {
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "Card tests")?;
    let root = Path::new(&p.path);
    let project = &p.id.to_string();
    let path = manuscript_metadata_path(root, STORY, ID)?;
    let body = "🌊 Private manuscript\r\n***\r\nSecond";
    fs::write(path.with_extension("md"), body).unwrap();
    let before = fs::read(&path).unwrap();
    let first = read_locked(root, project, STORY)?;
    assert_eq!(first.cards.len(), 2);
    assert_eq!(first.cards[1].start, Some(body.find("Second").unwrap() - 2));
    assert!(first.cards.iter().all(|c| c.scene_id.is_none()));
    assert_eq!(fs::read(&path).unwrap(), before);
    change(
        root,
        project,
        json!({"kind":"plan","index":0,"plan":{"title":"Storm","year":0,"time_order":0,"notes":"Secret synopsis"}}),
    )?;
    change(root, project, json!({"kind":"plan","unwritten":true,"title":"Promise"}))?;
    let board = read_locked(root, project, STORY)?;
    let text = serde_json::to_string(&board).unwrap();
    assert!(!text.contains("Private manuscript") && !text.contains("Secret synopsis"));
    let written = board.cards[0].scene_id.as_deref().unwrap();
    let future = board.cards[2].scene_id.as_deref().unwrap();
    assert_eq!(board.cards[2].state, "planned");
    check_scene_links(root, project, STORY, false, &[(ID, written)])?;
    check_scene_links(root, project, STORY, true, &[(ID, future)])?;
    assert!(check_scene_links(root, project, STORY, false, &[(ID, future)]).is_err());
    let version = reader_version(root, project, STORY, Some(written))?;
    assert!(reader_version(root, project, STORY, Some(future)).is_err());
    change(root, project, json!({"kind":"move","index":0,"to":1}))?;
    let moved = read_locked(root, project, STORY)?;
    assert_ne!(version, reader_version(root, project, STORY, Some(written))?);
    assert_eq!(moved.cards[1].scene_id.as_deref(), Some(written));
    assert_eq!(moved.cards[1].plan["time_order"], 0);
    assert_eq!(moved.cards[1].plan["year"], 0);
    assert!(change(root,project,json!({"kind":"plan","index":1,"plan":{"event":"lost","year":null},"expectedEvent":{"id":"lost","project_id":project}})).unwrap_err().contains("event changed"));
    Ok(())
}

/// A copied chapter is never evidence of a unique scene. Sparse oversized files are not read.
#[test]
fn repeated_identities_and_omissions_fail_closed() -> Result<(), String> {
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "Ambiguity")?;
    let root = Path::new(&p.path);
    let project = &p.id.to_string();
    let path = manuscript_metadata_path(root, STORY, ID)?;
    fs::write(path.with_extension("md"), "Private prose").unwrap();
    change(root, project, json!({"kind":"plan","index":0,"plan":{}}))?;
    let mut raw: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    raw["id"] = json!("copy");
    raw["content_path"] = json!("stories/story-main/manuscript/copy.md");
    raw["metadata_path"] = json!("stories/story-main/manuscript/copy.json");
    let copy = path.with_file_name("copy.json");
    fs::write(&copy, raw.to_string()).unwrap();
    fs::copy(path.with_extension("md"), copy.with_extension("md")).unwrap();
    let board = read_locked(root, project, STORY)?;
    assert_eq!(board.cards.len(), 2);
    assert!(board.cards.iter().all(|row| row.state == "ambiguous"));
    let id = board.cards[0].scene_id.as_deref().unwrap();
    assert!(check_scene_links(root, project, STORY, true, &[(ID, id)]).is_err());
    assert!(reader_version(root, project, STORY, None).is_err());
    fs::File::create(copy.with_extension("md")).unwrap().set_len(4 * MIB + 1).unwrap();
    let partial = read_locked(root, project, STORY)?;
    assert_eq!(partial.cards.len(), 1);
    assert_eq!(partial.omissions.len(), 1);
    assert!(check_scene_links(root, project, STORY, true, &[(ID, id)]).is_err());
    fs::write(path.with_extension("md"), "Changed\n***\nChanged").unwrap();
    let missing = read_locked(root, project, STORY)?;
    assert!(missing.cards.iter().any(|c| c.state == "detached"));
    fs::write(path.with_extension("md"), "Private prose\n***\nPrivate prose").unwrap();
    let twins = read_locked(root, project, STORY)?;
    assert!(twins.cards.iter().any(|c| c.state == "ambiguous" && c.index.is_none()));
    Ok(())
}
