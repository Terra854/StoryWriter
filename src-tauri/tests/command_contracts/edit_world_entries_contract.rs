// Locks the Tauri command contract for Edit World Entries and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::world_store_edit_world_entries::{
    accept_world_entry_edit_proposal, propose_world_entry_edit, read_world_entry,
    reject_world_entry_edit_proposal, update_world_entry,
};
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::{
    ApplyWorldEntryEditProposalRequest, ReadWorldEntryRequest, RejectWorldEntryEditProposalRequest,
    UpdateWorldEntryRequest, WorldEntryEditProposalRequest, WorldFactInput,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that edit world entry commands save details and stage ai proposals.
#[test]
fn edit_world_entry_commands_save_details_and_stage_ai_proposals() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "World Project").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category");
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.category.id.clone(),
        name: "Lyra".to_string(),
        status: "draft".to_string(),
        summary: "Bell listener.".to_string(),
    })
    .expect("entry")
    .entry;

    let saved = update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.category.id,
        name: "Lyra Venn".to_string(),
        aliases: vec!["Lyra".to_string()],
        status: "canon".to_string(),
        summary: "Listens for bells.".to_string(),
        notes: "Private notes.".to_string(),
        facts: vec![WorldFactInput {
            id: None,
            predicate: "hears".to_string(),
            value: "inner gate bell".to_string(),
            source: Some("manual".to_string()),
            status: Some("accepted".to_string()),
            valid_from: None,
            valid_to: None,
            valid_from_order: None,
            valid_to_order: None,
            confidence: Some(0.9),
        }],
    })
    .expect("save entry");

    assert_eq!(saved.entry.name, "Lyra Venn");
    assert_eq!(saved.facts[0].predicate, "hears");
    assert_eq!(saved.workspace.world_entries[0].name, "Lyra Venn");

    let proposal = propose_world_entry_edit(WorldEntryEditProposalRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        instruction: "Add that she studies gate acoustics.".to_string(),
        draft: None,
    })
    .expect("proposal")
    .proposal;
    assert_eq!(proposal.status, "proposed");

    let still_saved = read_world_entry(ReadWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
    })
    .expect("read after proposal");
    assert!(!still_saved.notes.contains("gate acoustics"));

    let rejected = reject_world_entry_edit_proposal(RejectWorldEntryEditProposalRequest {
        proposal: proposal.clone(),
    })
    .expect("reject");
    assert_eq!(rejected.proposal.status, "rejected");

    let accepted = accept_world_entry_edit_proposal(ApplyWorldEntryEditProposalRequest {
        project_path: project.path,
        proposal,
    })
    .expect("accept proposal");
    assert!(accepted.notes.contains("gate acoustics"));
}
