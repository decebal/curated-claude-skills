// Template: jemallocator global allocator swap.
// Insertion point: top of your binary's `src/main.rs` (or lib crate root for lib tests).
// Cargo.toml dep (Linux + macOS; not Windows):
//   [target.'cfg(not(target_env = "msvc"))'.dependencies]
//   tikv-jemallocator = "0.6"
// Prefer this over mimalloc for long-running servers with high allocation churn;
// prefer mimalloc for CPU-bound general workloads. Always measure before committing.

#[cfg(not(target_env = "msvc"))]
use tikv_jemallocator::Jemalloc;

#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;

fn main() {
    // Your existing main body goes here.
}
