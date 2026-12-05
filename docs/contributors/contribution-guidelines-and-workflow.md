# Contribution Guidelines and Suggested Workflow

Orderflow is a library used by applications that may depend on its Rust APIs,
native ABI, language bindings, persisted formats, and operational behavior.
A contribution should make one clearly owned behavior easier to use or
understand without adding complexity its users do not need.

The tracked [`CONTRIBUTING.md`](https://github.com/gregorian-09/orderflow/blob/main/CONTRIBUTING.md) is the complete public
contributor contract. This page summarizes the main rules and suggests one way
to work through a change. Contributors may use another workflow if it still
meets the project's compatibility, quality, documentation, and review
requirements.

## Project rules

### Keep the change focused

- Identify the owner of the behavior before editing. Keep provider protocol
  details in adapters, canonical events and analytics in core crates, order
  state in execution crates, and language-specific behavior in bindings.
- Prefer the smallest complete change that solves the stated problem. Avoid
  unrelated refactors, duplicate abstractions, speculative extension points,
  and new configuration when a direct contract is sufficient.
- Keep modules cohesive. A new file should have one recognizable
  responsibility and should make the code easier to locate and review.
- Preserve the existing API by default. Prefer additive methods or types over
  changing existing signatures, field meanings, enum values, defaults, or error
  behavior.

### Make behavior safe and predictable

- Treat provider messages, configuration, persisted files, and foreign
  pointers as untrusted. Validate lengths, values, identity, sequence, and
  capacity before they affect state.
- Use checked arithmetic and explicit units for prices, quantities, and time.
  Preserve provider sequence and timestamp meaning; do not invent missing
  precision or continuity.
- Give fallible state changes clear failure semantics. Validate and reserve
  before mutation where practical; document any external side effect that
  cannot be rolled back.
- Keep hot paths bounded and easy to inspect. Account for allocation, locking,
  blocking work, callbacks, and work that grows with history or input size.
- Keep credentials, private certificates, restricted captures, and customer
  data out of source control, logs, examples, and public evidence.

### Treat documentation and tests as part of the behavior

- Add tests for the observable contract, including relevant invalid input,
  bounds, state transitions, and recovery behavior.
- Document public Rust items and user-facing C, Python, and Java behavior.
  Explain units, defaults, ownership, errors, blocking, and compatibility where
  they matter.
- In reference pages, link each named API symbol inline to its exact
  declaration or implementation. Explain the user-visible concept before
  requiring readers to inspect source.
- Update the nearest index when adding a reference page. Keep generated
  inventories synchronized through their owning tools.
- State what a test, benchmark, fixture, or provider profile demonstrates and
  what it does not demonstrate. Local simulation is not provider certification.

## One suggested workflow

Use these steps as a guide; combine or reorder them to fit the change.

```mermaid
flowchart LR
    A[Understand the behavior] --> B[Find the owning contract]
    B --> C[Choose one focused change]
    C --> D[Implement and cover failure cases]
    D --> E[Update docs and generated references]
    E --> F[Run relevant checks]
    F --> G[Review the diff and explain the impact]
```

1. **Understand the user-visible behavior.** Read the related concept, guide,
   API page, issue, or regression report. Write down the expected behavior and
   the cases that must remain unchanged.
2. **Find the owner and source of truth.** Use the
   [codebase map](codebase-map-and-learning-path.md) to locate the public
   contract, implementation, tests, and documentation. Check whether the
   behavior crosses a binding or persisted format.
3. **Choose a small acceptance boundary.** State what should be true when the
   change is complete. Split independent work instead of combining it into one
   large refactor.
4. **Implement at the correct layer.** Keep one owner for each responsibility
   and avoid adding another path when an existing API can express the contract.
5. **Cover both success and failure.** Add or update tests for the intended
   path and the relevant boundary cases before depending on a broad workspace
   result.
6. **Update the user-facing reference.** Describe how a caller uses the
   behavior, how it fails, and any compatibility impact. Link mentioned
   symbols directly to source declarations.
7. **Run checks that match the change.** Start with the narrowest relevant
   check, then expand to feature, binding, documentation, or workspace checks
   as needed. See [Build and Verification](build-and-verification.md).
8. **Review the final diff.** Confirm that it contains only the intended
   behavior, tests, and documentation, and summarize compatibility and
   verification evidence in the pull request.

## Pull request information that helps review

A concise pull request description usually includes:

- the problem and the user-visible outcome;
- the owning crate or binding and the main contract changed;
- compatibility implications for Rust, C, Python, Java, persisted data, and
  features, as applicable;
- the important failure cases and recovery behavior;
- commands or CI checks run and their results;
- limits of fixtures, benchmarks, or external evidence.

Use the repository's conventional commit guidance when committing. A focused
commit is useful for review and rollback, but contributors can follow their
usual branch and commit workflow if the resulting change remains clear and
reviewable.
