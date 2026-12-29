//! Commit a bounded set of new sources, reservations and retry receipts under one editor lock.
use super::{destination, Group, ImportedItem, Job, Receipt, Receipts, Request, Target};
use crate::{
    models::{
        world_category::WorldCategory, world_store_create_world_entries::CreateWorldEntryRequest,
    },
    services::{
        document_store::{
            create_chapters::{stage_chapter, stage_import_timestamp},
            structural::{ensure_folder, pretty},
        },
        project_store::{
            atomic_write::{read_optional, SaveTransaction},
            project_lifecycle::read_workspace_with_check,
        },
        world_store::create_world_entries::stage_entry,
    },
};
use std::{collections::HashSet, path::Path};

/// The same reviewed destination and evolving ledger are checked again between transactions.
pub(super) struct Batch<'a> {
    pub req: &'a Request,
    pub target: &'a mut Target,
    pub history: &'a mut Receipts,
    pub before: &'a mut Option<String>,
    pub inventory: &'a super::discovery::Inventory,
}

impl Batch<'_> {
    /// Once the journal is prepared, recovery must finish these exact bytes as a single unit.
    pub fn write(&mut self, groups: &[Group], job: &Job) -> Result<Vec<ImportedItem>, String> {
        let root = Path::new(&self.req.project_path);
        // A pending editor or trash journal requires reopen and a fresh approval. Never
        // replay somebody else's transaction as a side effect of accepting this review.
        let mut tx = SaveTransaction::begin_review(
            root,
            &self.req.project_id,
            Path::new(&self.req.resolved_root),
        )?;
        let ws = read_workspace_with_check(root, &|| job.check())?;
        let mut req = self.req.clone();
        if req.import_as == "world_entry" && !self.target.new_category {
            req.world_category_id = Some(self.target.id.clone());
        }
        if destination(&req, &ws)? != *self.target {
            return Err("The import destination changed. Review again.".into());
        }
        let ledger = root.join("revisions/imports.json");
        if read_optional(&ledger)? != *self.before {
            return Err("Another import changed this project. Review again.".into());
        }
        if self.target.new_category {
            // No empty Imported category can survive a failed transaction.
            ensure_folder(root, Path::new("world"))?;
            let path = root.join("world/categories.json");
            let raw = read_optional(&path)?;
            let existing: Vec<WorldCategory> =
                serde_json::from_str(raw.as_deref().unwrap_or("[]")).map_err(|e| e.to_string())?;
            if !existing.is_empty() {
                return Err("World categories changed. Review again.".into());
            }
            let category = WorldCategory {
                id: self.target.id.clone(),
                project_id: req.project_id.clone(),
                name: self.target.label.clone(),
                plural_name: self.target.label.clone(),
                icon_key: "scroll".into(),
                accent_color: "#d4a24c".into(),
                display_order: 1,
                default_open: true,
            };
            tx.stage(&path, raw, pretty(&[category])?)?;
        }
        let mut order = ws
            .documents
            .iter()
            .filter(|d| d.story_id == self.target.id)
            .map(|d| d.display_order)
            .max()
            .unwrap_or(0);
        let mut reserved: HashSet<String> = if req.import_as == "world_entry" {
            ws.world_entries.into_iter().map(|w| w.id).collect()
        } else {
            HashSet::new()
        };
        let mut imported = vec![];
        for group in groups {
            job.check()?;
            let row = &group.row;
            let id = if req.import_as == "manuscript" {
                order = order.checked_add(1).ok_or("No more chapter positions.")?;
                stage_chapter(
                    &mut tx,
                    root,
                    &self.target.id,
                    &row.title,
                    &row.body,
                    order,
                    ("chapter", "draft"),
                    &reserved,
                )?
                .id
            } else {
                let request = CreateWorldEntryRequest {
                    project_path: req.project_path.clone(),
                    category_id: self.target.id.clone(),
                    name: row.title.clone(),
                    status: "draft".into(),
                    summary: row.summary.clone(),
                };
                stage_entry(&mut tx, root, &req.project_id, &request, &row.body, &reserved)?.id
            };
            reserved.insert(id.clone());
            for member in &group.members {
                let prior =
                    self.history.0.entry(member.receipt.clone()).or_insert_with(|| Receipt {
                        identity: None,
                        equivalent: member.equivalent.clone(),
                        created: vec![],
                    });
                prior.identity = Some(member.identity.clone());
                prior.created.push(id.clone());
            }
            imported.push(ImportedItem {
                item_id: id,
                kind: req.import_as.clone(),
                title: row.title.clone(),
                source_path: row.source_path.clone(),
            });
        }
        stage_import_timestamp(root, &mut tx, &req.project_id)?;
        let after = serde_json::to_string(self.history).map_err(|e| e.to_string())?;
        tx.stage(&ledger, self.before.clone(), after.clone())?;
        super::discovery::recheck(self.inventory, groups, job)?;
        job.check()?;
        tx.commit()?;
        self.target.new_category = false;
        *self.before = Some(after);
        Ok(imported)
    }
}
