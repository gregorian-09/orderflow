# Runtime integration tests

Tests are grouped into `config/`, `engine/`, `subscriptions/`, `observability/`, `safety/`, and `composition/`.
Shared synthetic venue fixtures remain in `of_adapters/tests/support/`.

Explicit `[[test]]` entries preserve the original Cargo target names, so
`cargo test -p of_runtime --test subscription_batch` continues to run the same
suite. Add a `[[test]]` entry for each new integration suite; automatic discovery
is disabled.
