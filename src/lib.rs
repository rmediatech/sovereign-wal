//! # Sovereign WAL (`sovereign-wal`)
//! OJP SQLite WAL Hardening, Foreign-Key Enforcement & Truncate Checkpointing.

pub mod provenance;
pub mod wal;

pub use provenance::{verify_sovereign_watermark, SOVEREIGN_LEDGER_MARK, SOVEREIGN_MASTER_KEY_ID};
pub use wal::{checkpoint_truncate, harden_connection, open_hardened_wal, open_in_memory_hardened, DEFAULT_BUSY_TIMEOUT_MS};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum WalError {
    #[error("SQLite error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
