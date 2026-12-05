# Build and Verification

Choose verification for the behavior and compatibility surfaces changed. A
focused test gives fast feedback; broader checks catch interactions with
features, bindings, and generated references. The repository's full commands
and expected gates are listed in
[`CONTRIBUTING.md`](https://github.com/gregorian-09/orderflow/blob/main/CONTRIBUTING.md) and CI.

## Start with the affected crate

For Rust changes, run the relevant crate tests first:

```bash
cargo test -p <crate>
```

Check formatting and linting for the changed workspace:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Feature-gated adapter or persistence changes should include the supported
feature combinations relevant to that code. A no-default-features build is
useful when optional dependencies or feature gates changed:

```bash
cargo test -p of_adapters --no-default-features
cargo test -p of_adapters --features binance
```

For changes that can affect shared behavior or release compatibility, expand
to the workspace feature matrix:

```bash
cargo test --workspace --all-features
cargo test --workspace --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
```

Use the workspace's declared Rust version when changing MSRV-sensitive APIs or
dependencies. Do not raise the minimum compiler version implicitly.

## Check the affected boundary

| Change | Useful checks |
| --- | --- |
| Rust public API | Crate tests, rustdoc warnings, and `cargo semver-checks` against the intended baseline |
| C ABI | Build `of_ffi_c`, check the API manifest and exported symbols, and run native integration tests |
| Python or Java wrapper | Run wrapper tests and smoke examples against the matching native library |
| Persisted data | Test round trips, old fixtures, invalid/truncated inputs, bounds, and recovery behavior |
| Provider adapter | Test supported features, sequencing, malformed input, reconnect/recovery, and relevant integration composition |
| Documentation | Check local links, Mermaid syntax, inline source links, and generated reference freshness |

For C ABI changes, the relevant entry points include
[`check_api_manifest.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/check_api_manifest.py),
[`check_ffi_exports.sh`](https://github.com/gregorian-09/orderflow/blob/main/tools/check_ffi_exports.sh), and
[`check_binding_parity.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/check_binding_parity.py). For language
bindings, use the test commands in the root contribution guide and the
per-language [C](../guides/integrate-with-c-python-or-java.md),
[Python](../api-reference/python-runtime.md), and
[Java](../api-reference/java-runtime.md) references.

## Documentation validation scope

The MkDocs build and `tools/check_docs.sh` validate the `docs/` reference,
including page navigation and rendered Mermaid diagrams. For a documentation
change, also verify relative links and source line targets and review the page
in the rendered site; a successful build cannot establish that explanations,
examples, or provider assumptions are semantically correct.

## Report what was checked

In the pull request, list the commands that apply to the change and their
results. If a check could not be run, name the unverified boundary and explain
what evidence is still available. A successful unit test or local benchmark
does not imply provider certification, ABI compatibility, or production
capacity unless that claim was specifically checked.
