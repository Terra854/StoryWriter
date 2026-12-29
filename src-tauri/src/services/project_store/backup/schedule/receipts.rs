//! Keep ownership evidence on this device. A verified copy alone does not identify the
//! schedule which created it. Never infer ownership from a directory name or project UUID.
use super::super::{storage, verify, BackupIndex, CHANGED, INDEX, SEAL};
use super::{destination, identity, write_json, Schedule, ACCESS, INVALID};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// A receipt records the exact directory object before publish, preserved by rename.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    pub name: String,
    pub created: i64,
    pub bytes: u64,
    folder_id: String,
    digest: String,
    /// Only a verified move may set this value. Retired copies are never managed again.
    pub retired: Option<String>,
}

/// Each new enable or destination change starts a fresh catalog. Disabling a schedule
/// retires its pointer without transferring ownership of historical copies to its successor.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct Catalog {
    pub id: Uuid,
    pub source: PathBuf,
    pub project_id: String,
    source_id: String,
    pub parent: PathBuf,
    parent_id: String,
    pub copies: Vec<Receipt>,
}

/// Limit local input and validate shape before any path from a receipt can be used.
fn read(path: &Path) -> Result<Catalog, String> {
    serde_json::from_slice(&storage::bounded_read(path, 32 * 1024 * 1024)?)
        .map_err(|_| INVALID.into())
}

impl Catalog {
    /// Bind a new grant to a single project and destination directory, including volume identity.
    pub fn new(source: &Path, project_id: &str, parent: &Path) -> Result<Self, String> {
        Ok(Self {
            id: Uuid::new_v4(),
            source: source.into(),
            project_id: project_id.into(),
            source_id: storage::directory_id(source)?,
            parent: parent.into(),
            parent_id: storage::directory_id(parent)?,
            copies: Vec::new(),
        })
    }

    /// An absent catalog is never permission to adopt existing folders.
    pub fn load(
        path: &Path,
        saved: &Schedule,
        source: &Path,
        project: &str,
    ) -> Result<Option<Self>, String> {
        let Some(id) = saved.schedule_id else {
            return Ok(None);
        };
        let catalog = read(&path.with_extension(format!("{id}.receipts")))?;
        if catalog.id != id
            || catalog.parent != saved.parent
            || catalog.copies.last().is_none_or(|r| {
                r.name != saved.last_folder
                    || r.created != saved.last_success
                    || r.retired.is_some()
            })
        {
            return Err(INVALID.into());
        }
        catalog.check_roots(source, project)?;
        Ok(Some(catalog))
    }

    /// Never traverse redirects, cloned roots or a replacement drive using an old mount point.
    pub fn check_roots(&self, source: &Path, project: &str) -> Result<(), String> {
        if self.source != source
            || self.project_id != project
            || identity(source)? != project
            || storage::directory_id(source)? != self.source_id
            || storage::directory_id(&self.parent)? != self.parent_id
        {
            return Err("The project or backup location changed. Reconnect the original drive and review again.".into());
        }
        let mut names = HashSet::new();
        let mut ids = HashSet::new();
        for copy in &self.copies {
            destination(&self.parent, &copy.name)?;
            if !names.insert(copy.name.to_lowercase()) || !ids.insert(&copy.folder_id) {
                return Err(INVALID.into());
            }
        }
        Ok(())
    }

    /// Inspect contents independently of the local receipt before considering a copy for
    /// retirement. A byte-identical replacement directory still lacks the physical identity.
    pub fn validate(&self, copy: &Receipt) -> Result<PathBuf, String> {
        let path = destination(&self.parent, &copy.name)?;
        if copy.retired.is_some() || storage::directory_id(&path)? != copy.folder_id {
            return Err(CHANGED.into());
        }
        let index = verify(&path)?;
        if index.project_id != self.project_id
            || storage::bounded_read(&path.join(SEAL), 64)? != copy.digest.as_bytes()
            || index.files.values().map(|v| v.bytes).sum::<u64>() != copy.bytes
            || storage::directory_id(&path)? != copy.folder_id
        {
            return Err(CHANGED.into());
        }
        Ok(path)
    }

    /// This durable intent precedes the exclusive rename. Do not adopt a racing destination
    /// even if its inventory matches the contents of the proposed copy exactly.
    pub fn prepare(
        &mut self,
        path: &Path,
        stage: &Path,
        index: &BackupIndex,
        name: String,
        created: i64,
    ) -> Result<(), String> {
        self.check_roots(&self.source, &self.project_id)?;
        let digest = format!(
            "{:x}",
            Sha256::digest(storage::bounded_read(&stage.join(INDEX), 64 * 1024 * 1024)?)
        );
        self.copies.push(Receipt {
            name,
            created,
            bytes: index.files.values().map(|v| v.bytes).sum(),
            folder_id: storage::directory_id(stage)?,
            digest,
            retired: None,
        });
        write_json(path.with_extension("pending"), self).map_err(|_| ACCESS.into())
    }

    /// Persist retirements and ordinary publication receipts separately from the portable backup.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        write_json(path.with_extension(format!("{}.receipts", self.id)), self)
            .map_err(|_| ACCESS.into())
    }

    /// Finalize idempotently. A failure after either write leaves the pending intent for retry.
    pub fn commit(&self, path: &Path) -> Result<Schedule, String> {
        let latest = self.copies.last().ok_or(INVALID)?;
        let saved = Schedule {
            parent: self.parent.clone(),
            last_success: latest.created,
            last_folder: latest.name.clone(),
            schedule_id: Some(self.id),
            last_bytes: Some(latest.bytes),
        };
        self.save(path)?;
        write_json(path, &saved).map_err(|_| ACCESS)?;
        fs::remove_file(path.with_extension("pending")).map_err(|_| ACCESS)?;
        Ok(saved)
    }
}

/// A crash before rename leaves no final child. Only retire that intent once the original
/// volume is present. A published copy must pass its complete receipt before acknowledgement.
pub(super) fn reconcile(
    path: &Path,
    root: &Path,
    project: &str,
) -> Result<Option<Schedule>, String> {
    let pending = path.with_extension("pending");
    if !pending.try_exists().map_err(|_| ACCESS)? {
        return Ok(None);
    }
    let catalog = read(&pending)?;
    catalog.check_roots(root, project)?;
    let latest = catalog.copies.last().ok_or(INVALID)?;
    match fs::symlink_metadata(destination(&catalog.parent, &latest.name)?) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::remove_file(&pending).map_err(|_| ACCESS)?;
            Ok(None)
        }
        Err(_) => Err(ACCESS.into()),
        Ok(_) => {
            catalog.validate(latest)?;
            catalog.commit(path).map(Some)
        }
    }
}
