//! # Hardened SQLite WAL Connection & Checkpoint Engine (OJP)

use crate::WalError;
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

pub const DEFAULT_BUSY_TIMEOUT_MS: u64 = 5_000;

pub fn open_hardened_wal(path: &Path, busy_timeout_ms: u64) -> Result<Connection, WalError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let conn = Connection::open(path)?;
    harden_connection(&conn, busy_timeout_ms)?;
    Ok(conn)
}

pub fn open_in_memory_hardened() -> Result<Connection, WalError> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(conn)
}

pub fn harden_connection(conn: &Connection, busy_timeout_ms: u64) -> Result<(), WalError> {
    conn.busy_timeout(Duration::from_millis(busy_timeout_ms.max(100)))?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;",
    )?;
    Ok(())
}

pub fn checkpoint_truncate(conn: &Connection) -> Result<(), WalError> {
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    Ok(())
}
