// Template: iai-callgrind deterministic instruction-count benchmark for CI gating.
// Insertion point: `benches/<name>.rs` in your crate (e.g., `benches/iai.rs`).
// Cargo.toml:
//   [dev-dependencies]
//   iai-callgrind = "0.14"
//
//   [[bench]]
//   name = "iai"          # must match the file name without extension
//   harness = false
//
// Requires valgrind on the runner. Linux-only; on macOS, skip this bench in CI.
// The regression threshold is enforced by the CI workflow comparing baselines;
// this file just declares the benchmarks.

use iai_callgrind::{library_benchmark, library_benchmark_group, main};

fn prepare_input() -> Vec<u64> {
    (0..1024).collect()
}

fn hot(data: &[u64]) -> u64 {
    data.iter().sum()
}

#[library_benchmark]
fn bench_hot() -> u64 {
    let input = prepare_input();
    std::hint::black_box(hot(std::hint::black_box(&input)))
}

#[library_benchmark]
#[bench::small(100)]
#[bench::medium(1_000)]
#[bench::large(10_000)]
fn bench_hot_scaled(n: usize) -> u64 {
    let input = (0..n as u64).collect::<Vec<_>>();
    std::hint::black_box(hot(std::hint::black_box(&input)))
}

library_benchmark_group!(
    name = hot_path;
    benchmarks = bench_hot, bench_hot_scaled
);

main!(library_benchmark_groups = hot_path);
