//! Exercise real story files and private comparison tokens with no editor, model or user project.
use super::*;
use crate::services::project_store::project_lifecycle::create_project;

/// Keep the temporary project alive for the lifetime of all requests.
struct Book {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    project: String,
}

impl Book {
    /// Use the same qualified chapter identities and sidecars as an opened manuscript.
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project(tmp.path(), "Draft").unwrap();
        Self { _tmp: tmp, root: project.path.into(), project: project.id.to_string() }
    }

    /// Send the same flattened request shape as desktop IPC.
    fn request(&self, mut action: Value) -> Request {
        action["project_path"] = json!(self.root);
        action["resolved_root"] = json!(self.root.canonicalize().unwrap());
        action["project_id"] = json!(self.project);
        action["story_id"] = json!("story-main");
        serde_json::from_value(action).unwrap()
    }

    /// Create or change a saved chapter without opening the editor.
    fn chapter(&self, id: &str, title: &str, order: i32, text: &str) {
        let dir = "stories/story-main/manuscript";
        let mut doc: Value = serde_json::from_str(
            &fs::read_to_string(self.root.join(dir).join("chapter-1.json")).unwrap(),
        )
        .unwrap();
        let meta = format!("{dir}/{id}.json");
        let body = format!("{dir}/{id}.md");
        doc["id"] = json!(id);
        doc["title"] = json!(title);
        doc["display_order"] = json!(order);
        doc["content_path"] = json!(body);
        doc["metadata_path"] = json!(meta);
        fs::write(self.root.join(meta), doc.to_string()).unwrap();
        fs::write(self.root.join(body), text).unwrap();
    }

    /// Capture a complete saved generation in one command.
    fn capture(&self, name: &str) -> Value {
        run(self.request(json!({"action":"capture","name":name}))).unwrap()
    }
}

/// Inserting a different chapter shifts positions but should not invent reorder events.
#[test]
fn compares_by_identity_preserving_names_order_removals_and_exact_text() {
    let book = Book::new();
    book.chapter("chapter-1", "One", 1, "Opening\r\n🌍\r\n");
    book.chapter("two", "Two", 2, "Same");
    book.chapter("old", "Old", 3, "Removed text");
    let first = book.capture("After beta read");
    let dir = book.root.join("stories/story-main/manuscript");
    for ext in ["json", "md"] {
        fs::remove_file(dir.join(format!("old.{ext}"))).unwrap();
    }
    book.chapter("new", "Old", 0, "Added");
    let changed = run(book.request(json!({"action":"compare","from_id":first["id"]}))).unwrap();
    assert!(changed["chapters"].as_array().unwrap().iter().all(|r| r["reordered"] == false));
    book.chapter("chapter-1", "New opening", 3, "Rewritten\n");
    let second = book.capture("After edits");
    let compare = json!({"action":"compare","from_id":first["id"],"to_id":second["id"]});
    let results = run(book.request(compare.clone())).unwrap();
    let rows = results["chapters"].as_array().unwrap();
    assert_eq!(rows[0]["id"], "new");
    assert_eq!(rows[0]["change"], "added");
    assert_eq!(rows[1]["id"], "two");
    assert_eq!(rows[1]["reordered"], true);
    assert_eq!(rows[1]["text_changed"], false);
    assert_eq!(rows[2]["renamed"], true);
    assert_eq!(rows[2]["text_changed"], true);
    assert_eq!(rows[3]["change"], "removed");
    assert!(!results.to_string().contains("Removed text"));
    book.chapter("chapter-1", "Later", 3, "Later on disk");
    assert_eq!(run(book.request(compare)).unwrap(), results);
    let read = run(book.request(json!({
        "action":"inspect", "from_id":first["id"],"to_id":second["id"],
        "document_id":"chapter-1","token":results["token"]
    })))
    .unwrap();
    assert_eq!(read["before"]["content"], "Opening\r\n🌍\r\n");
    assert_eq!(read["after"]["content"], "Rewritten\n");
    assert!(read["diff"].as_str().unwrap().contains("-Opening"));
}

/// A fresh compare must precede staging, including when only metadata changed externally.
#[test]
fn refuses_stale_sources_redirects_and_damaged_milestones_without_writing_prose() {
    let book = Book::new();
    let first = book.capture("Empty first draft");
    book.chapter("chapter-1", "New", 1, "Work in progress");
    let compare = json!({"action":"compare","from_id":first["id"]});
    let result = run(book.request(compare.clone())).unwrap();
    let inspect = json!({"action":"inspect","from_id":first["id"],"token":result["token"],"document_id":"chapter-1"});
    let read = run(book.request(inspect.clone())).unwrap();
    assert_eq!(read["before"]["content"], "");
    assert_eq!(read["after"]["content"], "Work in progress");
    book.chapter("chapter-1", "New title", 1, "Work in progress");
    assert!(run(book.request(inspect)).is_err());
    let other = book.capture("Another");
    let path = book.root.join(FOLDER).join(format!("{}.json", first["id"].as_str().unwrap()));
    let damaged = fs::read_to_string(&path).unwrap().replace("Empty first draft", "Tampered");
    fs::write(&path, &damaged).unwrap();
    assert!(run(book.request(compare)).is_err());
    let list = run(book.request(json!({"action":"list"}))).unwrap();
    assert_eq!(list["damaged"], 1);
    assert_eq!(list["milestones"][0]["id"], other["id"]);
    assert_eq!(fs::read_to_string(path).unwrap(), damaged);
    let mut wrong = book.request(json!({"action":"capture","name":"Replaced"}));
    wrong.project_id = Uuid::new_v4().to_string();
    assert!(run(wrong).is_err());
    let mut redirected = book.request(json!({"action":"list"}));
    redirected.resolved_root = book.root.join("changed");
    assert!(run(redirected).is_err());
    assert!(run(book.request(json!({"action":"capture","name":"  "}))).is_err());
    assert_eq!(
        fs::read_to_string(book.root.join("stories/story-main/manuscript/chapter-1.md")).unwrap(),
        "Work in progress"
    );
}

/// A broken owner or a pending save makes partial capture unsafe.
#[test]
fn invalid_inventory_and_unpublished_transactions_cannot_create_snapshots() {
    let book = Book::new();
    let capture = json!({"action":"capture","name":"Version"});
    let pending = book.root.join("revisions/.pending-editor-save");
    fs::write(&pending, "interrupted").unwrap();
    assert!(run(book.request(capture.clone())).is_err());
    assert_eq!(fs::read_to_string(&pending).unwrap(), "interrupted");
    fs::remove_file(pending).unwrap();
    let mut traversal = book.request(capture.clone());
    traversal.story_id = "../outside".into();
    assert!(run(traversal).is_err());
    let sidecar = book.root.join("stories/story-main/manuscript/chapter-1.json");
    let mut data: Value = serde_json::from_str(&fs::read_to_string(&sidecar).unwrap()).unwrap();
    data["story_id"] = json!("another");
    fs::write(sidecar, data.to_string()).unwrap();
    assert!(run(book.request(capture)).is_err());
    assert!(!book.root.join(FOLDER).exists());
}

/// Sparse files trip metadata checks before allocating bodies. No incomplete snapshot is created.
#[test]
fn input_limits_reject_large_chapters_sidecars_and_aggregate_work() {
    let book = Book::new();
    let capture = json!({"action":"capture","name":"Version"});
    let dir = book.root.join("stories/story-main/manuscript");
    let enlarge = |file: &str, size| {
        fs::OpenOptions::new().write(true).open(dir.join(file)).unwrap().set_len(size).unwrap();
    };
    enlarge("chapter-1.md", CHAPTER_BYTES + 1);
    assert_eq!(run(book.request(capture.clone())).unwrap_err(), STORY_LIMIT);
    enlarge("chapter-1.md", 0);
    enlarge("chapter-1.json", DESCRIPTOR_BYTES + 1);
    assert_eq!(run(book.request(capture)).unwrap_err(), STORY_LIMIT);
    assert!(!book.root.join(FOLDER).exists());
    // The same bounded reader enforces the remaining aggregate budget, even for small inputs.
    fs::write(dir.join("chapter-1.md"), "exact").unwrap();
    let r = book.request(json!({"action":"list"}));
    let path = "stories/story-main/manuscript/chapter-1.md";
    assert_eq!(bounded_text(&r, path, 5, STORY_LIMIT).unwrap(), "exact");
    assert_eq!(bounded_text(&r, path, 4, STORY_LIMIT).unwrap_err(), STORY_LIMIT);
}

/// A newline-dense chapter remains inspectable. Only line tokenization is skipped.
#[test]
fn expensive_diffs_preserve_saved_text_and_oversized_siblings_do_not_hide_it() {
    let book = Book::new();
    let dense = "\n".repeat(50_001);
    book.chapter("chapter-1", "Many lines", 1, &dense);
    let saved = book.capture("Long draft");
    book.chapter("chapter-1", "Many lines", 1, "edited");
    let old = book.root.join(FOLDER).join(format!("{}.json", Uuid::new_v4()));
    fs::File::create(old).unwrap().set_len(FILE_BYTES + 1).unwrap();
    let listed = run(book.request(json!({"action":"list"}))).unwrap();
    assert_eq!(listed["oversized"], 1);
    assert_eq!(listed["milestones"][0]["id"], saved["id"]);
    let cmp = run(book.request(json!({"action":"compare","from_id":saved["id"]}))).unwrap();
    let inspected = run(book.request(json!({"action":"inspect","from_id":saved["id"],
        "document_id":"chapter-1","token":cmp["token"]})))
    .unwrap();
    assert_eq!(inspected["diff_omitted"], true);
    assert_eq!(inspected["before"]["content"], dense);
    assert_eq!(inspected["after"]["content"], "edited");
    assert!(!allow_diff(&"a".repeat(2 * 1024 * 1024), "b"));
}

/// A busy folder cannot consume the whole project lock at once or hide later valid checkpoints.
#[test]
fn history_continues_past_a_full_page_without_rereading_earlier_files() {
    let book = Book::new();
    let first = book.capture("Initial");
    let folder = book.root.join(FOLDER);
    let file = read(
        &book.request(json!({"action":"list"})),
        serde_json::from_value(first["id"].clone()).unwrap(),
        FILE_BYTES,
    )
    .unwrap();
    let mut snapshot = file.snapshot;
    for _ in 0..PAGE_FILES {
        snapshot.id = Uuid::new_v4();
        let path = folder.join(format!("{}.json", snapshot.id));
        fs::write(
            path,
            serde_json::to_vec(&json!({"checksum":digest(&snapshot).unwrap(),"snapshot":snapshot}))
                .unwrap(),
        )
        .unwrap();
    }
    let one = run(book.request(json!({"action":"list"}))).unwrap();
    assert_eq!(one["milestones"].as_array().unwrap().len(), PAGE_FILES);
    let two = run(book.request(json!({"action":"list","after":one["next"]}))).unwrap();
    assert!(two["next"].is_null());
    assert_eq!(two["milestones"].as_array().unwrap().len(), 1);
    assert!(!one["milestones"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == two["milestones"][0]["id"]));
}
