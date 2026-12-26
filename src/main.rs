//! eisenstein-tools — Unified dev tooling for the eisenstein crate
//!
//! Subcommands:
//!   bench     — Run benchmarks (drift, disk, snap, norm, full)
//!   fuzz      — Run property-based fuzz tests
//!   codegen   — Generate hex grid lookup tables

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("eisenstein-tools — Unified dev tooling for eisenstein");
        eprintln!();
        eprintln!("USAGE:");
        eprintln!("  eisenstein-tools bench   [--mode drift|disk|snap|norm|full]");
        eprintln!("  eisenstein-tools fuzz    [--target mul|add|norm|d6|disk|all]");
        eprintln!("  eisenstein-tools codegen [--lang rust|c|python|js|json]");
        eprintln!("  eisenstein-tools check   (runs fuzz + bench in CI mode)");
        eprintln!();
        eprintln!("Each subcommand delegates to the corresponding workspace crate.");
        return ExitCode::FAILURE;
    }

    let subcommand = &args[1];
    let sub_args = &args[2..];

    match subcommand.as_str() {
        "bench" => {
            // Delegate to eisenstein-bench binary
            let status = std::process::Command::new("cargo")
                .args(["run", "-p", "eisenstein-bench", "--"])
                .args(sub_args)
                .current_dir(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".into()))
                .status()
                .expect("failed to run eisenstein-bench");
            if status.success() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "fuzz" => {
            // Run property tests from eisenstein-fuzz-tests
            let status = std::process::Command::new("cargo")
                .args(["test", "-p", "eisenstein-fuzz-tests"])
                .args(sub_args)
                .current_dir(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".into()))
                .status()
                .expect("failed to run eisenstein-fuzz-tests");
            if status.success() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "codegen" => {
            // Delegate to hexgrid-gen binary
            let status = std::process::Command::new("cargo")
                .args(["run", "-p", "hexgrid-gen", "--"])
                .args(sub_args)
                .current_dir(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".into()))
                .status()
                .expect("failed to run hexgrid-gen");
            if status.success() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "check" => {
            // CI mode: run fuzz tests + benchmarks
            eprintln!("=== eisenstein-tools check (CI mode) ===\n");

            eprintln!("[1/2] Running fuzz tests...");
            let fuzz = std::process::Command::new("cargo")
                .args(["test", "-p", "eisenstein-fuzz-tests"])
                .status()
                .expect("failed to run fuzz tests");

            if !fuzz.success() {
                eprintln!("FAILED: fuzz tests");
                return ExitCode::FAILURE;
            }
            eprintln!("PASSED: fuzz tests\n");

            eprintln!("[2/2] Running benchmarks (full mode)...");
            let bench = std::process::Command::new("cargo")
                .args(["run", "-p", "eisenstein-bench", "--", "full"])
                .status()
                .expect("failed to run benchmarks");

            if !bench.success() {
                eprintln!("FAILED: benchmarks");
                return ExitCode::FAILURE;
            }
            eprintln!("PASSED: benchmarks\n");

            eprintln!("=== All checks passed ===");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("Unknown subcommand: {}", other);
            eprintln!("Run 'eisenstein-tools' for usage.");
            ExitCode::FAILURE
        }
    }
}
