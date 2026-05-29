# makefile-perf.mk — Make fragment for the rust-perf pipeline.
# Usage: `include makefile-perf.mk` from your top-level Makefile, or copy
# the targets directly. Override the variables below per-invocation:
#
#   make PACKAGE=allsource-core BENCH=iai WORKLOAD="./target/release/core --ingest-bench" perf-pgo
#
# Requires: cargo-pgo, samply (Phase 2a), valgrind (Linux, for iai-callgrind).
# Install cargo-pgo: `cargo install cargo-pgo && rustup component add llvm-tools-preview`

PACKAGE   ?=
BENCH     ?= iai
WORKLOAD  ?= ./target/release/$(PACKAGE)
THRESHOLD ?= 3

.PHONY: perf-baseline perf-alloc-check perf-flamegraph perf-heap perf-pgo perf-bolt perf-regression

## perf-baseline: Record a deterministic instruction-count baseline via iai-callgrind.
perf-baseline:
	cargo bench --package $(PACKAGE) --bench $(BENCH) -- --save-baseline main

## perf-alloc-check: Confirm a `#[global_allocator]` is wired up.
perf-alloc-check:
	@grep -rn '#\[global_allocator\]' src/ crates/ apps/ 2>/dev/null \
	  || echo "no #[global_allocator] detected — see templates/allocator-mimalloc.rs"

## perf-flamegraph: CPU flamegraph via samply (opens in Firefox Profiler).
perf-flamegraph:
	cargo build --release --package $(PACKAGE)
	samply record $(WORKLOAD)

## perf-heap: Heap profile via dhat-rs — writes dhat-heap.json (open in DHAT viewer).
perf-heap:
	cargo build --release --package $(PACKAGE) --features dhat-heap
	$(WORKLOAD)
	@echo "open dhat-heap.json at https://nnethercote.github.io/dh_view/dh_view.html"

## perf-pgo: Instrument, collect a profile against the workload, optimize.
perf-pgo:
	cargo pgo build --package $(PACKAGE)
	cargo pgo run --package $(PACKAGE) -- $(WORKLOAD)
	cargo pgo optimize build --package $(PACKAGE)

## perf-bolt: BOLT pass on top of the PGO-optimized binary. Requires LLVM 14+.
perf-bolt:
	cargo pgo bolt build --with-pgo --package $(PACKAGE)
	cargo pgo bolt run --with-pgo --package $(PACKAGE) -- $(WORKLOAD)
	cargo pgo bolt optimize --with-pgo --package $(PACKAGE)

## perf-regression: Compare tree vs saved main baseline; fail on >THRESHOLD% regression.
perf-regression:
	cargo bench --package $(PACKAGE) --bench $(BENCH) -- --baseline main \
	  | tee /tmp/perf-regression.txt
	@python3 -c "import re, sys; \
	text = open('/tmp/perf-regression.txt').read(); \
	worst = max((float(m.group(1)) for m in re.finditer(r'Instructions:.*?Change:\s*([+-]?\d+\.?\d*)%', text, re.DOTALL)), default=0.0); \
	t = float('$(THRESHOLD)'); \
	print(f'worst instruction regression: {worst:.2f}% (threshold {t}%)'); \
	sys.exit(1 if worst > t else 0)"
