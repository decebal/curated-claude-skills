# justfile-perf.just — `just` targets for the rust-perf pipeline.
# Usage: copy this file into your repo as `justfile` (or `include` it from
# your existing justfile). Override the variables below per-invocation:
#
#   just package=allsource-core bench=iai workload="./target/release/core --ingest-bench" perf-pgo
#
# Requires: cargo-pgo, samply (Phase 2a), valgrind (Linux, for iai-callgrind).
# Install cargo-pgo: `cargo install cargo-pgo && rustup component add llvm-tools-preview`

# Cargo package to operate on.
package := env_var_or_default("PACKAGE", "")
# iai-callgrind bench target name (matches benches/<bench>.rs with harness=false).
bench := env_var_or_default("BENCH", "iai")
# The workload command to drive PGO/BOLT profiling runs and flamegraphs.
# Must be deterministic and representative of production use.
workload := env_var_or_default("WORKLOAD", "./target/release/$PACKAGE")
# Regression threshold (%) for `perf-regression`.
threshold := env_var_or_default("THRESHOLD", "3")

# Record a deterministic instruction-count baseline via iai-callgrind.
perf-baseline:
    cargo bench --package {{package}} --bench {{bench}} -- --save-baseline main

# Confirm a `#[global_allocator]` is wired up; print a reminder if not.
perf-alloc-check:
    @grep -rn '#\[global_allocator\]' src/ crates/ apps/ 2>/dev/null \
      || echo "no #[global_allocator] detected — see templates/allocator-mimalloc.rs"

# CPU flamegraph via samply (opens in Firefox Profiler).
perf-flamegraph:
    cargo build --release --package {{package}}
    samply record {{workload}}

# Heap profile via dhat-rs — writes dhat-heap.json (open in DHAT viewer).
perf-heap:
    cargo build --release --package {{package}} --features dhat-heap
    {{workload}}
    @echo "open dhat-heap.json at https://nnethercote.github.io/dh_view/dh_view.html"

# PGO: instrument, collect a profile against the workload, optimize.
perf-pgo:
    cargo pgo build --package {{package}}
    cargo pgo run --package {{package}} -- {{workload}}
    cargo pgo optimize build --package {{package}}

# BOLT pass on top of the PGO-optimized binary. Requires LLVM 14+.
perf-bolt:
    cargo pgo bolt build --with-pgo --package {{package}}
    cargo pgo bolt run --with-pgo --package {{package}} -- {{workload}}
    cargo pgo bolt optimize --with-pgo --package {{package}}

# Compare the current tree against the saved `main` baseline; fail on >threshold% regression.
# This is the same check the CI workflow runs (templates/ci-perf-regression.yml).
perf-regression:
    cargo bench --package {{package}} --bench {{bench}} -- --baseline main \
      | tee /tmp/perf-regression.txt
    @python3 -c "\
    import re, sys; \
    text = open('/tmp/perf-regression.txt').read(); \
    worst = max((float(m.group(1)) for m in re.finditer(r'Instructions:.*?Change:\s*([+-]?\d+\.?\d*)%', text, re.DOTALL)), default=0.0); \
    t = float('{{threshold}}'); \
    print(f'worst instruction regression: {worst:.2f}% (threshold {t}%)'); \
    sys.exit(1 if worst > t else 0)"
