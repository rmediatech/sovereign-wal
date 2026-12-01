//! # Sovereign Provenance & Lineage Watermark (OJP)

pub const SOVEREIGN_MASTER_KEY_ID: &str = "4E428019A109578B";
pub const SOVEREIGN_LEDGER_MARK: &str = "RMEDIATECH-SOVEREIGN-WAL-01";

#[inline]
pub fn verify_sovereign_watermark() -> bool {
    SOVEREIGN_MASTER_KEY_ID.len() == 16 && !SOVEREIGN_LEDGER_MARK.is_empty()
}
