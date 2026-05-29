// Template: in-process pprof CPU profiling endpoint for an axum HTTP server.
// Insertion point: wherever you assemble your Router (e.g., `src/http.rs`).
// Cargo.toml:
//   [features]
//   profiling = ["dep:pprof"]
//
//   [dependencies]
//   pprof = { version = "0.14", default-features = false, features = ["flamegraph", "prost-codec", "cpp"], optional = true }
//   axum = "0.8"
//   tokio = { version = "1", features = ["time"] }
//   serde = { version = "1", features = ["derive"] }
//
// Build: `cargo build --release --features profiling`
// Fetch: `curl 'http://127.0.0.1:3900/debug/pprof/profile?seconds=30' > cpu.pb`
// Visualize: `go tool pprof -http=:8080 cpu.pb` or upload to pprof.me.
// NEVER expose this endpoint without auth or a private network. Gate it behind
// admin auth, a private route prefix, or bind only to localhost in production.
// prost-codec and protobuf-codec are mutually exclusive; this template picks
// prost-codec so `Profile::encode` comes from the prost Message trait.

#[cfg(feature = "profiling")]
use pprof::protos::Message as _;

#[cfg(feature = "profiling")]
use axum::{
    extract::Query,
    http::{header, StatusCode},
    response::IntoResponse,
    routing::get,
    Router,
};
#[cfg(feature = "profiling")]
use serde::Deserialize;
#[cfg(feature = "profiling")]
use std::time::Duration;

#[cfg(feature = "profiling")]
#[derive(Deserialize)]
struct ProfileParams {
    seconds: Option<u64>,
}

#[cfg(feature = "profiling")]
async fn profile_handler(Query(p): Query<ProfileParams>) -> impl IntoResponse {
    let duration = Duration::from_secs(p.seconds.unwrap_or(30).min(120));

    let guard = match pprof::ProfilerGuardBuilder::default()
        .frequency(100)
        .blocklist(&["libc", "libgcc", "pthread", "vdso"])
        .build()
    {
        Ok(g) => g,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("pprof guard init failed: {e}"),
            )
                .into_response();
        }
    };

    tokio::time::sleep(duration).await;

    let report = match guard.report().build() {
        Ok(r) => r,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("pprof report build failed: {e}"),
            )
                .into_response();
        }
    };

    let profile = match report.pprof() {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("pprof encode failed: {e}"),
            )
                .into_response();
        }
    };

    let mut buf = Vec::new();
    if let Err(e) = profile.encode(&mut buf) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("protobuf encode failed: {e}"),
        )
            .into_response();
    }

    (
        [(header::CONTENT_TYPE, "application/octet-stream")],
        buf,
    )
        .into_response()
}

#[cfg(feature = "profiling")]
pub fn profiling_routes() -> Router {
    Router::new().route("/debug/pprof/profile", get(profile_handler))
}

#[cfg(not(feature = "profiling"))]
pub fn profiling_routes() -> axum::Router {
    axum::Router::new()
}
