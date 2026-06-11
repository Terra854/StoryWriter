// Implements backend service logic for Db. Service modules own business rules so command
// handlers remain small and predictable.
use rusqlite::{Connection, Result};
use std::path::Path;

/// Implements the init db operation for Db.
pub fn init_db<P: AsRef<Path>>(db_path: P) -> Result<Connection> {
    let conn = Connection::open(db_path)?;

    // Create settings table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS settings (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            ai_endpoint_url TEXT NOT NULL,
            active_theme TEXT NOT NULL,
            last_project_path TEXT
        )",
        [],
    )?;

    // Create facts table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS facts (
            id TEXT PRIMARY KEY,
            subject_id TEXT NOT NULL,
            predicate TEXT NOT NULL,
            object_value TEXT NOT NULL,
            source_file TEXT NOT NULL,
            canon_status TEXT NOT NULL,
            timestamp_order INTEGER
        )",
        [],
    )?;

    // Insert default settings if they don't exist
    conn.execute(
        "INSERT OR IGNORE INTO settings (id, ai_endpoint_url, active_theme) VALUES (1, 'http://localhost:8080', 'dark')",
        [],
    )?;

    Ok(conn)
}
