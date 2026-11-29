//! Optional allocation counters used by the standalone performance harness.
//!
//! The feature-gated allocator wrapper records allocation, reallocation, deallocation, byte, and
//! failure counts around a separately replayed benchmark workload. Keeping measurement in this
//! binary avoids changing library allocators or adding instrumentation overhead to normal
//! adapter/runtime builds.
//!
//! Key declarations and helpers are `AllocationCounts`, `enabled`, `measure_if_requested`. The file
//! is grouped under `examples/perf_harness/src` beside `main`; the enclosing directory separates
//! this responsibility from adjacent module concerns.

/// Allocation activity observed during one separate benchmark replay.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct AllocationCounts {
    pub(crate) alloc_calls: u64,
    pub(crate) alloc_bytes: u64,
    pub(crate) realloc_calls: u64,
    pub(crate) realloc_bytes: u64,
    pub(crate) dealloc_calls: u64,
    pub(crate) dealloc_bytes: u64,
    pub(crate) allocation_failures: u64,
}

impl AllocationCounts {
    pub(crate) fn total_allocation_calls(self) -> u64 {
        self.alloc_calls.saturating_add(self.realloc_calls)
    }

    pub(crate) fn total_allocated_bytes(self) -> u64 {
        self.alloc_bytes.saturating_add(self.realloc_bytes)
    }
}

#[cfg(feature = "allocation-metrics")]
mod enabled {
    use super::AllocationCounts;
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::hint::spin_loop;
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

    #[derive(Default)]
    struct Counters {
        alloc_calls: AtomicU64,
        alloc_bytes: AtomicU64,
        realloc_calls: AtomicU64,
        realloc_bytes: AtomicU64,
        dealloc_calls: AtomicU64,
        dealloc_bytes: AtomicU64,
        allocation_failures: AtomicU64,
    }

    impl Counters {
        fn reset(&self) {
            self.alloc_calls.store(0, Ordering::Relaxed);
            self.alloc_bytes.store(0, Ordering::Relaxed);
            self.realloc_calls.store(0, Ordering::Relaxed);
            self.realloc_bytes.store(0, Ordering::Relaxed);
            self.dealloc_calls.store(0, Ordering::Relaxed);
            self.dealloc_bytes.store(0, Ordering::Relaxed);
            self.allocation_failures.store(0, Ordering::Relaxed);
        }

        fn snapshot(&self) -> AllocationCounts {
            AllocationCounts {
                alloc_calls: self.alloc_calls.load(Ordering::Relaxed),
                alloc_bytes: self.alloc_bytes.load(Ordering::Relaxed),
                realloc_calls: self.realloc_calls.load(Ordering::Relaxed),
                realloc_bytes: self.realloc_bytes.load(Ordering::Relaxed),
                dealloc_calls: self.dealloc_calls.load(Ordering::Relaxed),
                dealloc_bytes: self.dealloc_bytes.load(Ordering::Relaxed),
                allocation_failures: self.allocation_failures.load(Ordering::Relaxed),
            }
        }
    }

    static COUNTERS: Counters = Counters {
        alloc_calls: AtomicU64::new(0),
        alloc_bytes: AtomicU64::new(0),
        realloc_calls: AtomicU64::new(0),
        realloc_bytes: AtomicU64::new(0),
        dealloc_calls: AtomicU64::new(0),
        dealloc_bytes: AtomicU64::new(0),
        allocation_failures: AtomicU64::new(0),
    };
    static TRACKING: AtomicBool = AtomicBool::new(false);
    // Lets measurement shutdown wait for allocator hooks that entered while tracking was enabled.
    static ACTIVE_HOOKS: AtomicUsize = AtomicUsize::new(0);

    struct CountingAllocator;

    #[global_allocator]
    static GLOBAL: CountingAllocator = CountingAllocator;

    struct TrackingToken(bool);

    impl TrackingToken {
        fn enter() -> Self {
            if !TRACKING.load(Ordering::Acquire) {
                return Self(false);
            }

            ACTIVE_HOOKS.fetch_add(1, Ordering::AcqRel);
            if TRACKING.load(Ordering::Acquire) {
                Self(true)
            } else {
                ACTIVE_HOOKS.fetch_sub(1, Ordering::Release);
                Self(false)
            }
        }
    }

    impl Drop for TrackingToken {
        fn drop(&mut self) {
            if self.0 {
                ACTIVE_HOOKS.fetch_sub(1, Ordering::Release);
            }
        }
    }

    struct MeasurementGuard;

    impl MeasurementGuard {
        fn finish(self) -> AllocationCounts {
            TRACKING.store(false, Ordering::Release);
            // The benchmark is synchronous today, but this also closes the snapshot race if a mode adds workers.
            while ACTIVE_HOOKS.load(Ordering::Acquire) != 0 {
                spin_loop();
            }
            COUNTERS.snapshot()
        }
    }

    impl Drop for MeasurementGuard {
        fn drop(&mut self) {
            TRACKING.store(false, Ordering::Release);
            while ACTIVE_HOOKS.load(Ordering::Acquire) != 0 {
                spin_loop();
            }
        }
    }

    #[allow(
        deprecated,
        reason = "AtomicU64::try_update is above the workspace Rust 1.88 MSRV"
    )]
    fn add(counter: &AtomicU64, value: u64) {
        let _ = counter.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
            Some(current.saturating_add(value))
        });
    }

    fn requested_bytes(size: usize) -> u64 {
        u64::try_from(size).unwrap_or(u64::MAX)
    }

    // SAFETY: Every allocation operation is forwarded unchanged to `System`; tracking uses only atomics.
    unsafe impl GlobalAlloc for CountingAllocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let tracking = TrackingToken::enter();
            // SAFETY: The caller's layout contract is forwarded unchanged to the system allocator.
            let pointer = unsafe { System.alloc(layout) };
            if tracking.0 {
                if pointer.is_null() {
                    add(&COUNTERS.allocation_failures, 1);
                } else {
                    add(&COUNTERS.alloc_calls, 1);
                    add(&COUNTERS.alloc_bytes, requested_bytes(layout.size()));
                }
            }
            pointer
        }

        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            let tracking = TrackingToken::enter();
            // SAFETY: The caller's layout contract is forwarded unchanged to the system allocator.
            let pointer = unsafe { System.alloc_zeroed(layout) };
            if tracking.0 {
                if pointer.is_null() {
                    add(&COUNTERS.allocation_failures, 1);
                } else {
                    add(&COUNTERS.alloc_calls, 1);
                    add(&COUNTERS.alloc_bytes, requested_bytes(layout.size()));
                }
            }
            pointer
        }

        unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            let tracking = TrackingToken::enter();
            // SAFETY: The caller guarantees that pointer and layout describe a live system allocation.
            let new_pointer = unsafe { System.realloc(pointer, layout, new_size) };
            if tracking.0 {
                if new_pointer.is_null() {
                    add(&COUNTERS.allocation_failures, 1);
                } else {
                    add(&COUNTERS.realloc_calls, 1);
                    add(&COUNTERS.realloc_bytes, requested_bytes(new_size));
                }
            }
            new_pointer
        }

        unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
            let tracking = TrackingToken::enter();
            // SAFETY: The caller guarantees that pointer and layout describe a live system allocation.
            unsafe { System.dealloc(pointer, layout) };
            if tracking.0 {
                add(&COUNTERS.dealloc_calls, 1);
                add(&COUNTERS.dealloc_bytes, requested_bytes(layout.size()));
            }
        }
    }

    pub(super) fn measure<T>(operation: impl FnOnce() -> T) -> (T, AllocationCounts) {
        COUNTERS.reset();
        TRACKING.store(true, Ordering::Release);
        let guard = MeasurementGuard;
        let result = operation();
        let counts = guard.finish();
        (result, counts)
    }
}

/// Runs one operation with allocation tracking when the binary was built with
/// `allocation-metrics`; otherwise it leaves the operation unexecuted.
pub(crate) fn measure_if_requested<T>(
    requested: bool,
    operation: impl FnOnce() -> T,
) -> Option<(T, AllocationCounts)> {
    if !requested {
        return None;
    }

    #[cfg(feature = "allocation-metrics")]
    {
        Some(enabled::measure(operation))
    }

    #[cfg(not(feature = "allocation-metrics"))]
    {
        let _ = operation;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::AllocationCounts;

    #[test]
    fn aggregate_counts_include_reallocations_and_saturate() {
        let counts = AllocationCounts {
            alloc_calls: u64::MAX,
            alloc_bytes: 10,
            realloc_calls: 1,
            realloc_bytes: 20,
            ..AllocationCounts::default()
        };

        assert_eq!(counts.total_allocation_calls(), u64::MAX);
        assert_eq!(counts.total_allocated_bytes(), 30);
    }
}
