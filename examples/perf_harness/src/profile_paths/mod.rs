pub(super) mod cme;
pub(super) mod nasdaq;

pub(super) fn run_cme(events: usize, bundle_path: Option<&str>, measure_allocations: bool) {
    cme::run_cme(events, bundle_path, measure_allocations);
}

pub(super) fn run_nasdaq(events: usize, bundle_path: Option<&str>, measure_allocations: bool) {
    nasdaq::run_nasdaq(events, bundle_path, measure_allocations);
}
