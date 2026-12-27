//! Disposable project-local passage index. Source files remain authoritative, even with matching timestamps.
use super::retrieval::{fold, passage_ranges};
use crate::models::story_memory::{source_version, SourceKey};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, time::Duration};

/// A field's normalized lookup text and original passage boundaries must be invalidated together.
#[derive(Serialize, Deserialize)]
pub(super) struct Projection {
    pub folded: String,
    pub ranges: Vec<(usize, usize)>,
}

impl Projection {
    /// A cache miss and a private editor overlay use exactly the same passage boundaries.
    pub(super) fn derive(text: &str) -> Self {
        Self { folded: fold(text), ranges: passage_ranges(text) }
    }

    /// Show a complete short sentence when possible. A long passage falls back to the anchored neighborhood.
    pub(super) fn excerpt<'a>(&self, text: &'a str, start: usize, end: usize) -> Option<&'a str> {
        let i = self.ranges.partition_point(|&(_, b)| b <= start);
        let &(a, b) = self.ranges.get(i)?;
        if a > start || b < end || b.saturating_sub(a) > 300 {
            return None;
        }
        text.get(a..b)
    }
}

/// Transactions are scoped to one project query. A dropped or cancelled transaction never publishes a partial refresh.
pub(super) struct PassageCache {
    conn: Connection,
}

impl PassageCache {
    /// Unsafe links, read-only projects, concurrent rebuilds or corruption use the same in-memory matcher.
    pub(super) fn open(root: &Path) -> Option<Self> {
        let folder = root.join("cache");
        fs::create_dir_all(&folder).ok()?;
        if fs::canonicalize(&folder).ok()? != fs::canonicalize(root).ok()?.join("cache") {
            return None;
        }
        for suffix in ["", "-journal", "-shm", "-wal"] {
            let file = folder.join(format!("story-memory.sqlite{suffix}"));
            if let Ok(meta) = fs::symlink_metadata(&file) {
                if !meta.is_file() || meta.file_type().is_symlink() {
                    return None;
                }
            }
        }
        let conn = Connection::open(folder.join("story-memory.sqlite")).ok()?;
        conn.busy_timeout(Duration::from_millis(25)).ok()?;
        conn.execute_batch("PRAGMA trusted_schema=OFF;
            BEGIN IMMEDIATE;
            CREATE TABLE IF NOT EXISTS passage_fields_v1(
                owner TEXT NOT NULL, field TEXT NOT NULL, version TEXT NOT NULL,
                projection TEXT NOT NULL, checksum TEXT NOT NULL, PRIMARY KEY(owner,field)) WITHOUT ROWID;
            CREATE TEMP TABLE seen(owner TEXT NOT NULL, field TEXT NOT NULL, PRIMARY KEY(owner,field)) WITHOUT ROWID;").ok()?;
        Some(Self { conn })
    }

    /// A digest over the current field detects external same-size changes and restored versions.
    /// No caller passes a buffer overlay to this method.
    pub(super) fn lookup(
        &self,
        source: &SourceKey,
        field: &str,
        text: &str,
    ) -> Option<(Projection, bool)> {
        let key = serde_json::to_string(source).ok()?;
        let version = source_version(text);
        self.conn
            .prepare_cached("INSERT OR IGNORE INTO seen VALUES(?1,?2)")
            .ok()?
            .execute(params![key, field])
            .ok()?;
        let row:Option<(String,String)>=self.conn.prepare_cached(
            "SELECT projection,checksum FROM passage_fields_v1 WHERE owner=?1 AND field=?2 AND version=?3").ok()?
            .query_row(params![key,field,version],|r| Ok((r.get(0)?,r.get(1)?))).optional().ok()?;
        if let Some((json, checksum)) = row {
            if source_version(&json) == checksum {
                if let Ok(projection) = serde_json::from_str::<Projection>(&json) {
                    return Some((projection, true));
                }
            }
        }
        let projection = Projection::derive(text);
        let json = serde_json::to_string(&projection).ok()?;
        self.conn
            .prepare_cached("INSERT OR REPLACE INTO passage_fields_v1 VALUES(?1,?2,?3,?4,?5)")
            .ok()?
            .execute(params![key, field, version, json, source_version(&json)])
            .ok()?;
        Some((projection, false))
    }

    /// A dirty owner still exists on disk. Preserve its saved rows without supplying any draft data.
    pub(super) fn retain_saved_owner(&self, source: &SourceKey) -> Option<()> {
        let key = serde_json::to_string(source).ok()?;
        self.conn.prepare_cached(
            "INSERT OR IGNORE INTO seen SELECT owner,field FROM passage_fields_v1 WHERE owner=?1")
            .ok()?.execute([key]).ok()?;
        Some(())
    }

    /// Only a complete owner inventory may prune. Filtered searches never delete other stories.
    pub(super) fn finish(self, full_inventory: bool) {
        if full_inventory
            && self
                .conn
                .execute(
                    "DELETE FROM passage_fields_v1 WHERE NOT EXISTS (SELECT 1 FROM seen
             WHERE seen.owner=passage_fields_v1.owner AND seen.field=passage_fields_v1.field)",
                    [],
                )
                .is_err()
        {
            return;
        }
        let _ = self.conn.execute_batch("COMMIT;");
    }
}
