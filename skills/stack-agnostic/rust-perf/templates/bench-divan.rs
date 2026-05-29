// Template: divan microbenchmark.
// Insertion point: `benches/<name>.rs` in your crate (e.g., `benches/hotpath.rs`).
// Cargo.toml:
//   [dev-dependencies]
//   divan = "0.1"
//
//   [[bench]]
//   name = "hotpath"   # must match the file name without extension
//   harness = false
//
// Run: `cargo bench --bench hotpath`
// Run with allocation counting: `cargo bench --bench hotpath -- --show-alloc-stats`

fn main() {
    divan::main();
}

#[divan::bench]
fn hot_function(bencher: divan::Bencher) {
    let input = prepare_input();
    bencher.bench(|| {
        // Replace with the function you want to benchmark.
        divan::black_box(hot(&input))
    });
}

#[divan::bench(args = [100u64, 1_000, 10_000])]
fn hot_function_scaled(bencher: divan::Bencher, n: u64) {
    let input: Vec<u64> = (0..n).collect();
    bencher.bench(|| divan::black_box(hot(&input)));
}

fn prepare_input() -> Vec<u64> {
    (0..1024).collect()
}

fn hot(data: &[u64]) -> u64 {
    data.iter().sum()
}
