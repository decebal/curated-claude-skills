// Template: dhat-rs heap profiling harness (DHAT-compatible, no Valgrind needed).
// Insertion point: replace your binary's `main` with this pattern, or add to a
// benchmark binary dedicated to heap profiling.
// Cargo.toml:
//   [features]
//   dhat-heap = ["dep:dhat"]
//
//   [dependencies]
//   dhat = { version = "0.3", optional = true }
//
// Build + run: `cargo run --release --features dhat-heap -- <your-workload-args>`
// Produces `dhat-heap.json` in CWD. Open in https://nnethercote.github.io/dh_view/dh_view.html
// Look for: large `.clone()` sites, Vec reallocations, repeated String allocs in hot loops.

#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();

    run_workload();
}

fn run_workload() {
    // Replace with the workload that exercises your hot allocation sites.
    // For a server binary, this might be a short in-process warm-up plus
    // a fixed number of synthetic requests. Keep it deterministic so the
    // heap report reflects the workload, not startup variance.
    let mut acc = 0u64;
    for i in 0..10_000u64 {
        let v: Vec<u64> = (0..i % 128).collect();
        acc = acc.wrapping_add(v.iter().sum::<u64>());
    }
    std::hint::black_box(acc);
}
