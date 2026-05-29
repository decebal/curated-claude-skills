// Template: mimalloc global allocator swap.
// Insertion point: top of your binary's `src/main.rs` (or lib crate root for lib tests).
// Cargo.toml dep:
//   [dependencies]
//   mimalloc = { version = "0.1", default-features = false }
// After swapping, re-run your iai-callgrind or divan baseline to measure the delta.

use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn main() {
    // Your existing main body goes here.
}
