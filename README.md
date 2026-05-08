# eisenstein-tools

**Bench. Fuzz. Codegen. One tool for the eisenstein ecosystem.**

Unified dev tooling for the [eisenstein](https://github.com/SuperInstance/eisenstein) crate. Combines three previously separate repos into one workspace:

- **bench** — CLI benchmark suite (drift, disk, snap, norm, full) — from `eisenstein-bench`
- **fuzz** — Property-based fuzz tests (6 targets, 13+ tests) — from `eisenstein-fuzz`
- **codegen** — Hex grid lookup table generator (Rust/C/Python/JS/JSON) — from `hexgrid-gen`

## Install

```bash
cargo install --git https://github.com/SuperInstance/eisenstein-tools
```

## Usage

```bash
# Run benchmarks
eisenstein-tools bench --mode full

# Run all fuzz tests
eisenstein-tools fuzz --target all

# Generate lookup tables
eisenstein-tools codegen --lang rust

# CI mode: fuzz + bench in one pass
eisenstein-tools check
```

## Why One Tool?

Previously these were four separate repos (`eisenstein-bench`, `eisenstein-fuzz`, `hexgrid-gen`, `arm-neon-eisenstein-bench`). They're internal dev tools with no external contributors — maintaining four CI pipelines, four `Cargo.toml` files, and four install commands was overhead with no upside. One workspace, one `cargo install`, one CI pipeline.

## Workspace Structure

```
eisenstein-tools/
├── src/main.rs                  # Top-level CLI dispatcher
├── crates/
│   ├── eisenstein-bench/        # Benchmark suite (5 modes)
│   ├── eisenstein-fuzz-tests/   # Property-based tests (6 targets)
│   └── hexgrid-gen/             # Code generator (5 languages)
└── Cargo.toml                   # Workspace config
```

## License

MIT OR Apache-2.0
