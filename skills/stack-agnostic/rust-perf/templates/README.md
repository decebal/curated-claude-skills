# rust-perf templates

Drop-in files referenced from `../SKILL.md`. Each template is self-contained — copy it into the target crate and follow the header comment for the `Cargo.toml` snippet and insertion point.

## Template index

| File | Stage | Purpose |
|---|---|---|
| `allocator-mimalloc.rs` | Phase 4a | Global allocator swap (CPU-bound / general) |
| `allocator-jemalloc.rs` | Phase 4a | Global allocator swap (long-running server) |
| `bench-divan.rs` | Phase 3 | Microbenchmark with allocation counters |
| `bench-iai-callgrind.rs` | Phase 3 | Deterministic instruction-count benchmark for CI gating |
| `pprof-endpoint-axum.rs` | Phase 2b | In-process CPU profiling HTTP endpoint |
| `dhat-heap.rs` | Phase 4b | Heap profiling harness |
| `makefile-perf.mk` | Phase 6 | `make` targets for the full pipeline |
| `taskfile-perf.yml` | Phase 6 | `task` (go-task) tasks for the full pipeline |
| `justfile-perf.just` | Phase 6 | `just` targets for the full pipeline |
| `ci-perf-regression.yml` | Phase 3 | Reusable GitHub Actions regression gate |

Pick one runner based on what the target repo already uses — don't add a second build-tool dependency just to use a template.

## Verifying templates compile

Each Rust template is validated by copying it into a throwaway crate, adding the Cargo.toml snippet from its header, and running `cargo check`.

```sh
tmp=$(mktemp -d)
cargo new --bin "$tmp/perf-tmp"
cd "$tmp/perf-tmp"

# 1. allocator-mimalloc
cp ~/.claude/skills/rust-perf/templates/allocator-mimalloc.rs src/main.rs
cat >> Cargo.toml <<'EOF'
mimalloc = { version = "0.1", default-features = false }
EOF
cargo check                                      # expect: Finished

# 2. allocator-jemalloc (separate tmpdir recommended; deps differ)

# 3. bench-divan
mkdir -p benches
cp ~/.claude/skills/rust-perf/templates/bench-divan.rs benches/hotpath.rs
# Add to Cargo.toml:
#   [dev-dependencies]
#   divan = "0.1"
#
#   [[bench]]
#   name = "hotpath"
#   harness = false
cargo check --benches                            # expect: Finished

# 4. bench-iai-callgrind (Linux only; requires valgrind at runtime, not build time)
mkdir -p benches
cp ~/.claude/skills/rust-perf/templates/bench-iai-callgrind.rs benches/iai.rs
# Add to Cargo.toml:
#   [dev-dependencies]
#   iai-callgrind = "0.14"
#
#   [[bench]]
#   name = "iai"
#   harness = false
cargo check --benches                            # expect: Finished

# 5. pprof-endpoint-axum (use prost-codec, not protobuf-codec)
cp ~/.claude/skills/rust-perf/templates/pprof-endpoint-axum.rs src/profiling.rs
# Add to Cargo.toml:
#   [features]
#   profiling = ["dep:pprof"]
#
#   [dependencies]
#   axum = "0.8"
#   tokio = { version = "1", features = ["time"] }
#   serde = { version = "1", features = ["derive"] }
#   pprof = { version = "0.14", default-features = false, features = ["flamegraph", "prost-codec", "cpp"], optional = true }
cargo check --features profiling                 # expect: Finished

# 6. dhat-heap
cp ~/.claude/skills/rust-perf/templates/dhat-heap.rs src/main.rs
# Add to Cargo.toml (see header comment). Ensure `dhat-heap` feature exists.
cargo check --features dhat-heap                 # expect: Finished

cd - && rm -rf "$tmp"
```

## Non-Rust templates

- `justfile-perf.just`: verify with `just --list --justfile templates/justfile-perf.just`
- `ci-perf-regression.yml`: validate with `actionlint templates/ci-perf-regression.yml` (or via `serde_yaml` round-trip)

## When to use which

See `../SKILL.md` Phase 0 detection logic and the Tool selection cheat-sheet. The templates are pointed at by the relevant phase — do not reach for them outside the staged pipeline.
