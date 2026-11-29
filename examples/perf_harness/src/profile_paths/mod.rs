//! Dispatches benchmark commands to venue-specific profile workloads.
//!
//! The module keeps CME channel-310 and Nasdaq transport setup in separate implementations while
//! providing a small shared entry point to the harness. Each profile function owns its
//! deterministic adapter, fixture, recovery path, and runtime composition; output serialization and
//! command parsing remain in the binary root.
//!
//! Key declarations and helpers are `cme`, `nasdaq`, `run_cme`, `run_nasdaq`. The file is grouped
//! under `examples/perf_harness/src/profile_paths` beside `cme`, `nasdaq`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

pub(super) mod cme;
pub(super) mod nasdaq;

pub(super) fn run_cme(events: usize, bundle_path: Option<&str>, measure_allocations: bool) {
    cme::run_cme(events, bundle_path, measure_allocations);
}

pub(super) fn run_nasdaq(events: usize, bundle_path: Option<&str>, measure_allocations: bool) {
    nasdaq::run_nasdaq(events, bundle_path, measure_allocations);
}
