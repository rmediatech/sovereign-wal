use sovereign_wal::{checkpoint_truncate, open_hardened_wal, DEFAULT_BUSY_TIMEOUT_MS};

#[test]
fn golden_path_wal_and_fk_enforced() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("nested/test.db");
    let conn = open_hardened_wal(&db, DEFAULT_BUSY_TIMEOUT_MS).unwrap();
    let mode: String = conn.query_row("PRAGMA journal_mode;", [], |r| r.get(0)).unwrap();
    let fk: i64 = conn.query_row("PRAGMA foreign_keys;", [], |r| r.get(0)).unwrap();
    assert_eq!(mode.to_lowercase(), "wal");
    assert_eq!(fk, 1);
}

#[test]
fn adversarial_red_crucible_fk_blocks_orphan_and_bad_path_fails() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_hardened_wal(&dir.path().join("fk.db"), DEFAULT_BUSY_TIMEOUT_MS).unwrap();
    conn.execute_batch("CREATE TABLE p(id INT PRIMARY KEY); CREATE TABLE c(pid INT REFERENCES p(id));").unwrap();
    assert!(conn.execute("INSERT INTO c(pid) VALUES (999)", []).is_err());
    assert!(open_hardened_wal(dir.path(), DEFAULT_BUSY_TIMEOUT_MS).is_err());
}

#[test]
fn environmental_chaos_checkpoint_truncate_succeeds() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_hardened_wal(&dir.path().join("chaos.db"), 1_000).unwrap();
    conn.execute_batch("CREATE TABLE t(v INT);").unwrap();
    for i in 0..200 {
        conn.execute("INSERT INTO t(v) VALUES (?1)", [i]).unwrap();
    }
    checkpoint_truncate(&conn).unwrap();
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM t", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 200);
}
