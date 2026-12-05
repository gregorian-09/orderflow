# Documentation and Release Workflow

Documentation, generated references, and release metadata are part of the
public contract. A change is easier to maintain when the source, examples,
tests, and user-facing explanation agree.

## Update documentation from the source of truth

Use the authoritative input for each kind of fact:

| Information | Authoritative source |
| --- | --- |
| Rust signatures, fields, units, and behavior | The owning crate declaration and implementation |
| C symbols and layouts | [`orderflow.h`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h), the implementation, and [`api_manifest.toml`](https://github.com/gregorian-09/orderflow/blob/main/bindings/api_manifest.toml) |
| Python native signatures | The C ABI and generated ctypes declarations; high-level lifecycle belongs to [`api.py`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py) |
| Java native signatures | The C ABI and [`OrderflowNative`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowNative.java); wrapper lifecycle belongs to [`OrderflowEngine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java) |
| Package versions and features | Cargo manifests and [`release.toml`](https://github.com/gregorian-09/orderflow/blob/main/release.toml) |
| Persisted formats | The format encoder/decoder and its versioned reference |
| Provider capabilities and maturity | Adapter descriptors, profile evidence, and provider-specific validation |

API Reference pages should explain the public contract in prose and link every
named symbol inline to its exact declaration or implementation. Keep examples
small enough to copy into an application, give code fences their actual
language, and state expected behavior and important limitations. Use a Mermaid
diagram when a lifecycle or data flow is clearer visually; keep the prose
complete without relying on the diagram alone.

When updating a reference page:

1. Find the public declaration and the behavior it delegates to.
2. Confirm units, defaults, feature gates, errors, ownership, bounds, and
   compatibility behavior from source and tests.
3. Link symbol names at the point where they are introduced.
4. Link to relevant tests as evidence of covered scenarios, without implying
   that tests establish untested provider or deployment behavior.
5. Update the nearest section index and the root [`docs/README.md`](../README.md).

## Generated references

Generated inventory and binding files have an owning generator. Update the
source inputs, run the generator's normal mode, and then check the result with
its `--check` mode. Do not make hand edits to generated files as a substitute
for fixing the generator or its input.

The current tools include:

- [`generate_docs_inventory.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_docs_inventory.py)
  for generated documentation inventory;
- [`generate_rust_surface.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_rust_surface.py) and
  [`generate_rust_values.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_rust_values.py) for Rust
  surface references;
- [`generate_binding_surface.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_binding_surface.py)
  and [`generate_binding_signatures.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_binding_signatures.py)
  for binding declarations;
- [`generate_package_matrix.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_package_matrix.py) and
  [`generate_crate_pages.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_crate_pages.py) for package
  and crate reference indexes;
- [`generate_api_inventory.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/generate_api_inventory.py) for the
  binding-to-C-ABI function inventory.

The documentation site and CI build the `docs/` tree. Generated inventories
help locate declarations and package surfaces; they do not replace the
semantic explanations in the reference pages. I check each changed page's
source links, code fences, diagrams, and section navigation, then run the
documented site checks before merging.

## Release and compatibility documentation

For a user-visible change, update the appropriate reference and guide, plus
release notes or changelog when the change belongs to a release. Explain which
package or binding changed, the compatibility effect, any migration needed,
and known limitations.

Treat Rust, C ABI, Python, Java, configuration, CLI, and persisted data as
separate compatibility surfaces. A coordinated release number does not replace
the package version, ABI version, or storage schema version. Use
[Versions, ABI, and Migration](../operations-and-compatibility/versions-abi-and-migration.md)
to identify which contract applies.

Release publication and version changes are maintainer-controlled. Contributors
can prepare and review the required source, tests, package metadata, release
notes, and validation evidence without publishing artifacts or creating a
release tag. The root [`CONTRIBUTING.md`](https://github.com/gregorian-09/orderflow/blob/main/CONTRIBUTING.md) and
[`release.toml`](https://github.com/gregorian-09/orderflow/blob/main/release.toml) describe the project's current rules and
coordination data.
