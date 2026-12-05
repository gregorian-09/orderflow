# Command-line and reference-generation tools

This page describes the command-line programs and generators that support replay, performance observation, API inventories, and documentation builds. They answer different questions. A successful generated inventory can establish structural parity; it cannot establish semantic correctness, live-provider behavior, or production performance.

## Persisted JSONL replay CLI

The `replay_cli` package reads persisted history through [`RollingStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L21). Its [`parse_request`](https://github.com/gregorian-09/orderflow/blob/main/examples/replay_cli/src/main.rs#L52) accepts zero to five positional arguments; [`run_request`](https://github.com/gregorian-09/orderflow/blob/main/examples/replay_cli/src/main.rs#L103) lists venues, lists symbols, or replays a selected venue/symbol with inclusive sequence bounds. [`format_event`](https://github.com/gregorian-09/orderflow/blob/main/examples/replay_cli/src/main.rs#L159) prints normalized book and trade rows, and [`usage`](https://github.com/gregorian-09/orderflow/blob/main/examples/replay_cli/src/main.rs#L172) is the command contract. The entry point is [`main`](https://github.com/gregorian-09/orderflow/blob/main/examples/replay_cli/src/main.rs#L17).

```sh
cargo run -p replay_cli -- ./market-data CME ESM6 100 200
```

The CLI is read-only: it does not alter persisted records, connect to a venue, reconstruct runtime readiness, or re-run analytics/signals. It reports persisted rows in the selected sequence range. Parse/usage errors exit with status 2; replay/storage failures exit with status 1.

## Performance harness

`perf_harness` is a configurable local harness. The [`main`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/main.rs#L871) dispatches `benchmark`, `cme-profile`, `nasdaq-itch`, `cme-runtime`, `nasdaq-runtime`, and `soak` modes. Workload builders and mode implementations are linked from [`run_benchmark`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/main.rs#L430), [`run_cme_profile_benchmark`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/main.rs#L639), [`run_nasdaq_itch_benchmark`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/main.rs#L776), [`run_cme`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/profile_paths/mod.rs#L15), [`run_nasdaq`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/profile_paths/mod.rs#L19), and [`run_soak`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/main.rs#L511).

```sh
cargo run --release -p perf_harness -- cme-runtime --events=200000 --bundle=/tmp/cme-runtime.json
cargo run --release -p perf_harness --features allocation-metrics -- benchmark --events=200000 --allocations
```

Workloads use synthetic inputs or local processing paths and can emit a measurement bundle. Results characterize that build, host, inputs, feature set, and run; they do not establish venue latency, production throughput, or a portable service-level guarantee. Allocation measurements require the `allocation-metrics` feature and should not be compared with a normal build as if instrumentation had no cost.

## C ABI manifest and binding parity

[`check_api_manifest.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/check_api_manifest.py#L1) reads `bindings/api_manifest.toml`, expands function groups in [`load_manifest`](https://github.com/gregorian-09/orderflow/blob/main/tools/check_api_manifest.py#L66), and compares declarations with the canonical C header. It checks manifest shape and header signature consistency; it does not call the native library or validate runtime semantics.

[`check_binding_parity.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/check_binding_parity.py#L1) compares manifest entries with low-level Python ctypes registrations and Java JNA declarations. Its [`parse_python_registrations`](https://github.com/gregorian-09/orderflow/blob/main/tools/check_binding_parity.py#L48) checks `argtypes`/`restype` registration and its Java parser inspects native declarations. Parity does not prove that pointer ownership, struct layout, callbacks, or high-level wrapper behavior are correct at runtime.

[`generate_api_inventory.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_api_inventory.py#L138) renders the manifest-backed C API inventory and binding matrix. Its `--check` mode detects stale generated output. It describes exported function signatures, ownership metadata, and binding exposure, not the semantic contracts in these API pages.

## Rust and documentation inventories

- [`generate_rust_surface.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_rust_surface.py#L171) generates crate/package surface data from Cargo metadata and source parsing.
- [`generate_rust_values.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_rust_values.py#L126) inventories Rust API values, including enum/constants and their declaration locations.
- [`generate_package_matrix.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_package_matrix.py#L135) produces a package/feature matrix from workspace metadata.
- [`generate_docs_inventory.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_docs_inventory.py#L239) records documentation files and navigation/index coverage.
- [`generate_crate_pages.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_crate_pages.py#L127) generates crate lookup pages.
- [`generate_binding_surface.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_binding_surface.py#L106) inventories public Python and Java declarations and whether source-level doc comments are present.

These scripts are inventory aids. Their output is generated from discoverable declarations and metadata; it does not explain each API's intended usage, semantic invariants, error behavior, concurrency, or compatibility guarantees. Review the source and linked contract pages for those details.

## Documentation build checks

[`check_docs.sh`](https://github.com/gregorian-09/orderflow/blob/main/tools/check_docs.sh#L1) runs documentation coverage and generated-inventory checks, Rust documentation generation, and the strict MkDocs build. [`build_docs.sh`](https://github.com/gregorian-09/orderflow/blob/main/tools/build_docs.sh#L1) builds Rust docs and the site. The [`mkdocs.yml`](https://github.com/gregorian-09/orderflow/blob/main/mkdocs.yml#L7) configuration builds the `docs/` reference tree. A clean result proves that configured checks passed for the selected local toolchain and configuration. It cannot prove the completeness or accuracy of prose, code examples' real-world assumptions, external venue facts, or supported deployment compatibility.

## See also

- [C ABI runtime and market-data functions](c-abi-runtime.md)
- [C ABI analytics queries](c-abi-analytics.md)
- [C ABI execution functions](c-abi-execution.md)
