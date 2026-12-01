//! # Sovereign WAL CLI — Thin OJP Shell (<= 65 lines)

use clap::{Parser, Subcommand};
use sovereign_wal::{checkpoint_truncate, open_hardened_wal, verify_sovereign_watermark, DEFAULT_BUSY_TIMEOUT_MS};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "sovereign-wal", version, about = "SQLite WAL Hardening & Checkpoint CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init { db: PathBuf },
    Checkpoint { db: PathBuf },
    Status { db: PathBuf },
}

fn main() -> ExitCode {
    assert!(verify_sovereign_watermark(), "Sovereign provenance tamper detected!");
    let timer = sovereign_telemetry::ExecutionTimer::start();
    let cli = Cli::parse();
    let (ok, op) = match cli.command {
        Commands::Init { db } => match open_hardened_wal(&db, DEFAULT_BUSY_TIMEOUT_MS) {
            Ok(_) => { println!("WAL hardened: {}", db.display()); (true, "wal.init") }
            Err(e) => { eprintln!("{e}"); (false, "wal.init") }
        },
        Commands::Checkpoint { db } => match open_hardened_wal(&db, DEFAULT_BUSY_TIMEOUT_MS).and_then(|c| checkpoint_truncate(&c)) {
            Ok(()) => { println!("WAL checkpoint TRUNCATE complete: {}", db.display()); (true, "wal.checkpoint") }
            Err(e) => { eprintln!("{e}"); (false, "wal.checkpoint") }
        },
        Commands::Status { db } => match open_hardened_wal(&db, DEFAULT_BUSY_TIMEOUT_MS) {
            Ok(c) => {
                let mode: String = c.query_row("PRAGMA journal_mode;", [], |r| r.get(0)).unwrap_or_default();
                let fk: i64 = c.query_row("PRAGMA foreign_keys;", [], |r| r.get(0)).unwrap_or(0);
                println!("journal_mode={mode} foreign_keys={fk}");
                (true, "wal.status")
            }
            Err(e) => { eprintln!("{e}"); (false, "wal.status") }
        },
    };
    if let Ok(sst) = sovereign_telemetry::TelemetryEngine::open("sovereign_wal_telemetry.db", None, 128) {
        let ev = sovereign_telemetry::TelemetryEvent::new("sovereign-wal", op, "local", "sovereign-wal", "exec", op, sovereign_telemetry::Severity::Info, sovereign_telemetry::RetentionTier::Forensic)
            .with_timing(Some(if ok { 0 } else { 1 }), timer.elapsed_nanos());
        sst.record(ev);
    }
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
